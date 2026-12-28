"""What every measuring tool needs: the pinned runner, an idle host, a build's record.

The measuring tools share it. The engine's own facts are in tools/project.json.
Standard library only, on Windows, Linux and macOS.

A tool that cannot vouch for its measurement raises `Refused`; `run_tool` turns
that into a message and exit status 2.
"""

from __future__ import annotations

import csv
import fnmatch
import hashlib
import io
import json
import os
import pathlib
import platform
import re
import subprocess
import sys
import time
from dataclasses import dataclass, field

TOOLS = pathlib.Path(__file__).resolve().parent
ROOT = TOOLS.parent
WINDOWS = os.name == "nt"
MACOS = sys.platform == "darwin"  # which has no way to pin a process to a core
PIN = TOOLS / "colosseum" / "colosseum.pin.json"
CLI = TOOLS / "bin" / ("colosseum-cli.exe" if WINDOWS else "colosseum-cli")
NETWORK_VARIABLE = "RAROG_EVALFILE"  # names the network file that build.rs puts inside a build


class Refused(Exception):
    """A measurement that could not be believed afterwards, so it is not made."""


def run_tool(main) -> None:
    """Run `main()` and exit with its status; a refusal exits 2 with its reason."""
    try:
        raise SystemExit(main())
    except Refused as reason:
        print(f"REFUSED: {reason}", file=sys.stderr)
        raise SystemExit(2) from None
    except KeyboardInterrupt:
        raise SystemExit(130) from None


# --- the project -------------------------------------------------------------


def load_project(path: pathlib.Path | None = None) -> dict:
    """tools/project.json: the engine's facts, with its paths made absolute."""
    path = path or TOOLS / "project.json"
    project = json.loads(path.read_text(encoding="utf-8"))
    for key in ("results_dir", "test_engines_dir", "book", "surfaces_dir"):
        if key not in project:
            raise Refused(f"{path} states no {key}")
        project[key] = ROOT / project[key]
    return project


def sha256(path: str | pathlib.Path) -> str:
    with open(path, "rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest().upper()


def load_json(path: str | pathlib.Path):
    return json.loads(pathlib.Path(path).read_text(encoding="utf-8-sig"))


# --- the runner --------------------------------------------------------------


@dataclass(frozen=True)
class Runner:
    path: pathlib.Path
    version: str
    sha256: str
    revision: str

    def json(self, args: list[str]) -> tuple[int, dict]:
        """One command's exit status and its JSON document. Its notes go to
        stderr, which is given back when there is no document to read."""
        done = subprocess.run([str(self.path), *map(str, args)], capture_output=True, text=True, encoding="utf-8")
        try:
            return done.returncode, json.loads(done.stdout)
        except json.JSONDecodeError:
            raise Refused(f"colosseum-cli {args[0]} exited {done.returncode}: "
                          f"{done.stderr.strip() or done.stdout.strip()}") from None


def version_tuple(text: str) -> tuple[int, ...]:
    found = re.search(r"(\d+)\.(\d+)\.(\d+)", text)
    if not found:
        raise Refused(f"no version in {text!r}")
    return tuple(map(int, found.groups()))


def this_platform() -> str:
    """This host as the runner's releases name it, such as linux-x64."""
    system = {"win32": "windows", "darwin": "macos"}.get(sys.platform, sys.platform)
    machine = platform.machine().lower()
    return f"{system}-{ {'amd64': 'x64', 'x86_64': 'x64', 'aarch64': 'arm64'}.get(machine, machine)}"


def read_pin(pin: pathlib.Path = PIN) -> dict:
    if not pin.is_file():
        raise Refused(f"no runner pin at {pin}")
    stated, build = load_json(pin), this_platform()
    if not re.fullmatch(r"[0-9A-F]{64}", stated.get("builds", {}).get(build, {}).get("sha256", "")):
        raise Refused(f"{pin} pins no runner for {build}")
    return stated


def pinned_cli(minimum: str = "0.7.0", cli: pathlib.Path | None = None, pin: pathlib.Path | None = None) -> Runner:
    """The staged runner, refused unless it is the pinned build. A runner that is
    not would report plausible numbers from an instrument nobody named."""
    cli, stated = cli or CLI, read_pin(pin or PIN)
    if not cli.is_file():
        raise Refused(f"no runner at {cli}; stage it with python tools/setup_tools.py")
    digest, wanted = sha256(cli), stated["builds"][this_platform()]["sha256"]
    if digest != wanted:
        raise Refused(f"the runner at {cli} is {digest}, not the pinned {wanted}; "
                      "stage it again with python tools/setup_tools.py")
    version = subprocess.run([str(cli), "--version"], capture_output=True, text=True, encoding="utf-8").stdout.strip()
    if version != stated["version"]:
        raise Refused(f"the runner calls itself {version!r}, the pin {stated['version']!r}")
    if version_tuple(version) < version_tuple(minimum):
        raise Refused(f"this tool needs colosseum-cli {minimum} or later; the pinned one is {version}")
    return Runner(cli.resolve(), version, digest, stated["revision"])


def core_count(runner: Runner) -> int:
    """The physical cores games may run on: the fast ones, where the system cannot
    be told to keep a game off the others."""
    if not MACOS:
        return len(physical_cores(runner))
    kinds = runner.json(["capabilities", "--json"])[1]["report"]["core_types"]
    if kinds["status"] != "available":
        raise Refused("the runner does not know how many fast cores this host has")
    return kinds["value"]["types"][0]["physical_cores"]


def physical_cores(runner: Runner) -> list[int]:
    """One logical CPU of each physical core, the lowest, in order."""
    _, answer = runner.json(["capabilities", "--json"])
    topology = answer["report"]["topology"]
    if topology["status"] != "available" or topology["value"]["sibling_mapping"]["status"] != "known":
        raise Refused("the runner does not know this host's physical cores")
    cores = topology["value"]["sibling_mapping"]["cores"]
    return sorted(min(cpu["group"] * 64 + cpu["number"] for cpu in core["logical_cpus"]) for core in cores)


# --- an idle host ------------------------------------------------------------


@dataclass
class HostState:
    busy_percent: float
    reasons: list[str] = field(default_factory=list)
    waived: bool = False


def running_processes() -> list[tuple[int, str]]:
    """(process ID, name without .exe) of every process this user can list."""
    if WINDOWS:
        listing = subprocess.run(["tasklist", "/fo", "csv", "/nh"], capture_output=True, text=True, errors="replace")
        rows = [row for row in csv.reader(io.StringIO(listing.stdout)) if len(row) > 1 and row[1].isdigit()]
        return [(int(row[1]), re.sub(r"\.exe$", "", row[0], flags=re.IGNORECASE)) for row in rows]
    if MACOS:
        listing = subprocess.run(["ps", "-axo", "pid=,comm="], capture_output=True, text=True, errors="replace")
        rows = [line.split(None, 1) for line in listing.stdout.splitlines()]
        return [(int(row[0]), pathlib.PurePosixPath(row[1]).name) for row in rows if len(row) == 2]
    found = []
    for entry in pathlib.Path("/proc").glob("[0-9]*"):
        try:
            # `comm` holds 15 characters; the program's own path holds the name.
            name = (entry / "comm").read_text(errors="replace").strip()
            command = (entry / "cmdline").read_bytes().split(b"\0")[0].decode(errors="replace")
        except OSError:
            continue  # it ended while it was being read
        found.append((int(entry.name), pathlib.PurePosixPath(command).name if command.startswith("/") else name))
    return found


def busy_processes(patterns: list[str]) -> list[str]:
    own = {os.getpid(), os.getppid()}
    return [f"{name} ({pid})" for pid, name in running_processes()
            if pid not in own and any(fnmatch.fnmatch(name.lower(), pattern.lower()) for pattern in patterns)]


def host_state(runner: Runner, project: dict, max_busy_percent: float, window: float = 3.0) -> HostState:
    """The host's load, as the runner reads it for a run, and what competes with one."""
    status, answer = runner.json(["host-load", "--json", "--window", window])
    cpus = answer.get("report", {}).get("cpus", [])
    if status != 0 or not cpus:
        raise Refused(f"colosseum-cli host-load read no CPU (exit {status})")
    state = HostState(100.0 * sum(cpu["mean"] for cpu in cpus) / len(cpus))
    if others := busy_processes(project["busy_processes"]):
        state.reasons.append(f"engine, runner or build processes are running: {', '.join(others)}")
    if state.busy_percent > max_busy_percent:
        state.reasons.append(f"the host is {state.busy_percent:.0f}% busy, over {max_busy_percent:.0f}%")
    return state


def assert_idle(runner: Runner, project: dict, allow: bool = False, max_busy_percent: float = 15.0) -> HostState:
    """A timed game measures the host as much as the engine."""
    state = host_state(runner, project, max_busy_percent)
    if state.reasons and not allow:
        raise Refused(f"the host is not idle: {'; '.join(state.reasons)}")
    state.waived = bool(state.reasons)
    return state


def wait_quiet(runner: Runner, project: dict, seconds: float = 60, max_busy_percent: float = 10,
               max_minutes: float = 30, clock=time.monotonic) -> HostState:
    """Return once the host has been quiet for `seconds` without a break."""
    deadline, since = clock() + 60 * max_minutes, None
    while True:
        state = host_state(runner, project, max_busy_percent)
        now = clock()
        since = None if state.reasons else (since if since is not None else now)
        if since is not None and now - since >= seconds:
            return state
        if now > deadline:
            raise Refused(f"the host was not quiet for {seconds:.0f} s in {max_minutes:.0f} minutes: "
                          f"{'; '.join(state.reasons) or 'the load keeps returning'}")


# --- a build's record --------------------------------------------------------


@dataclass(frozen=True)
class Build:
    """What the sidecar beside a binary says of it. Nothing else binds a
    measurement to a revision, a compiler and a bench."""

    path: pathlib.Path
    sha256: str
    tier: str
    pgo: bool
    kind: str  # release, tune, diag or profile
    arm: dict | None
    git_sha: str
    git_dirty: bool
    compiler: str
    bench_nodes: int | None
    network: dict | None = None  # the one inside the build: its name, SHA-256 and path

    @property
    def flavor(self) -> str:
        arm = f", {self.arm['option']}={self.arm['state']}" if self.arm else ""
        network = f", network {self.network['name']}" if self.network else ""
        return f"{self.tier} {self.kind}{', PGO' if self.pgo else ', no PGO'}{arm}{network}"


def network_to_embed() -> dict | None:
    """The network a build made now would carry, once its name is proved to be its content's."""
    if not (stated := os.environ.get(NETWORK_VARIABLE)):
        return None
    path = pathlib.Path(stated)
    if not path.is_absolute():
        raise Refused(f"{NETWORK_VARIABLE}={stated} is relative, and a build reads it from its own source tree; "
                      "give the whole path")
    if not path.is_file():
        raise Refused(f"no network at {NETWORK_VARIABLE}={stated}")
    digest = sha256(path)
    if path.stem != digest[:12].lower():
        raise Refused(f"{path} is not the network its name says: its content is {digest[:12].lower()}")
    return {"name": path.stem, "sha256": digest, "path": str(path)}


def network_layers(file: bytes) -> bytes:
    """The layers in a network's file, which stand after its header of 128 bytes: a row for each of 768 inputs,
    the biases and two for each of eight outputs, each of as many 16-bit values as the width at byte 20 says."""
    width = int.from_bytes(file[20:24], "little")
    return file[128:128 + (768 + 1 + 2 * 8) * 2 * width]


def check_embedded(engine: pathlib.Path, network: dict) -> None:
    """A source tree from before the networks ignores the variable, so the program itself is asked. It holds the
    layers in one piece, and the rest of the file only when its source is older than 2026-12-28."""
    path = pathlib.Path(network["path"])
    if sha256(path) != network["sha256"]:
        raise Refused(f"{path} changed while the engine was built")
    if network_layers(path.read_bytes()) not in engine.read_bytes():
        raise Refused(f"{engine.name} does not hold the network {network['name']}: its source embeds none")


def sidecar_path(engine: str | pathlib.Path) -> pathlib.Path:
    """<engine>.json, with .exe left out. Names hold dots, so nothing else is
    taken for an extension."""
    engine = pathlib.Path(engine)
    name = engine.name[:-4] if engine.name.lower().endswith(".exe") else engine.name
    return engine.with_name(name + ".json")


def _older_flavor(flavor: str) -> dict:
    """Schema 2 had one word for the three."""
    kind = "tune" if "tune" in flavor else "release"
    return {"tier": flavor.split("-")[0], "kind": kind, "pgo": flavor.endswith("-pgo")}


def read_sidecar(engine: str | pathlib.Path) -> Build:
    engine = pathlib.Path(engine)
    path = sidecar_path(engine)
    if not engine.is_file():
        raise Refused(f"no engine at {engine}")
    if not path.is_file():
        raise Refused(f"{engine.name} has no sidecar ({path.name}), so nothing binds it to a revision, a compiler "
                      "and a bench; build it with the project's test build, or name it a foreign engine")
    stated = load_json(path)
    if stated.get("schema_version") not in (2, 3):
        raise Refused(f"{path} has schema {stated.get('schema_version')}; this tool reads 2 and 3")
    kinds = _older_flavor(stated["flavor"]) if stated["schema_version"] == 2 else stated
    digest = sha256(engine)
    if digest != stated["binary_sha256"].upper():
        raise Refused(f"{path.name} describes another binary: it says {stated['binary_sha256']}, the file is {digest}")
    if stated["engine"] != engine.name:
        raise Refused(f"{path.name} names {stated['engine']}, not {engine.name}")
    if stated["verification"] != "bench":
        raise Refused(f"{engine.name} was never run: its sidecar says {stated['verification']}, not bench")
    return Build(engine.resolve(), digest, kinds["tier"], kinds["pgo"], kinds["kind"], stated.get("arm"),
                 stated["git_sha"], bool(stated["git_dirty"]), stated.get("compiler") or stated["rustc"],
                 stated["bench_nodes"], stated.get("network"))


def check_build(build: Build, bench: int | None = None, revision: str = "", allow_dirty: bool = False) -> None:
    """The registration against the record: a stale binary is the commonest
    wrong measurement, and a fingerprint the cheapest thing that catches it."""
    if build.git_dirty and not allow_dirty:
        raise Refused(f"{build.path.name} was built from uncommitted changes at {build.git_sha[:9]}, "
                      "so nothing measured on it can be reproduced")
    if bench is not None and build.bench_nodes != bench:
        raise Refused(f"wrong fingerprint: {build.path.name} benches {build.bench_nodes}, not the registered {bench}")
    if revision and not build.git_sha.startswith(revision):
        raise Refused(f"wrong revision: {build.path.name} was built at {build.git_sha[:9]}, not {revision}")


def check_arms(a: Build, b: Build) -> None:
    """Two arms built differently would measure the build, not the change."""
    if (a.tier, a.pgo, a.kind) != (b.tier, b.pgo, b.kind):
        raise Refused(f"the arms are built differently: {a.path.name} is {a.flavor}, {b.path.name} is {b.flavor}")
    if a.compiler != b.compiler:
        raise Refused(f"the arms have different compilers: {a.path.name} has {a.compiler}, {b.path.name} {b.compiler}")


def inspect_engine(runner: Runner, engine: str | pathlib.Path) -> dict:
    """The engine's name and its UCI options by name, from its handshake."""
    status, answer = runner.json(["engine", "inspect", "--json", engine])
    if status != 0:
        raise Refused(f"{engine} did not complete a UCI handshake (exit {status})")
    return {"name": answer["inspection"]["name"],
            "options": {option["name"]: option for option in answer["inspection"]["options"]}}


def engine_options(runner: Runner, engine: str | pathlib.Path) -> dict[str, dict]:
    return inspect_engine(runner, engine)["options"]


# --- finished runs -----------------------------------------------------------


def run_stats(runner: Runner, run: str | pathlib.Path) -> dict:
    """The runner's report of a finished run, from the run's own records."""
    status, answer = runner.json(["stats", "--json", run])
    if status != 0:
        raise Refused(f"colosseum-cli stats could not read {run} (exit {status})")
    return answer["report"]


def check_faults(report: dict, foreign: set[str], games: dict[str, int], time_loss_percent: float = 0.5,
                 foreign_percent: float = 1.0) -> list[str]:
    """Refuse a run whose faults make it no evidence; list the ones within the rule.

    A crash, an illegal move or a broken protocol by an engine of ours is never
    normal. Its time losses are, at a small rate: many games share one host. A
    foreign engine's faults are its own, up to a share of its games.
    """
    faults = report["faults"]
    if faults["infrastructure_faults"]:
        raise Refused(f"the runner recorded {faults['infrastructure_faults']} fault(s) of its own")
    accepted, count = [], {}
    for group in faults["faults"]:
        engine, line = group["engine"], (f"{group['engine']}: {group['kind']} in {group['phase']}, "
                                         f"{group['termination']}, scored {group['scored_as']}, {group['games']} game(s)")
        if engine not in games:
            raise Refused(f"a fault by an engine the run does not name: {line}")
        if engine not in foreign and group["termination"] != "TimeForfeit":
            raise Refused(f"void: {line}")
        count[engine] = count.get(engine, 0) + group["games"]
        accepted.append(line)
    for engine, faulted in count.items():
        limit = foreign_percent if engine in foreign else time_loss_percent
        if 100.0 * faulted > limit * games[engine]:
            raise Refused(f"void: {engine} faulted in {faulted} of {games[engine]} games, over {limit}%")
    return accepted


def host_load(run: str | pathlib.Path) -> str:
    """How much of a slot's CPU time went to work outside the run, in its worst slot."""
    groups = (load_json(pathlib.Path(run) / "run-record.json").get("host_load") or {}).get("groups") or []
    if not groups:
        return "work outside the run: not recorded"
    worst = [max(group[figure] for group in groups) for figure in ("mean", "p95", "max")]
    return "work outside the run, in its worst slot: mean {:.1%}, 95th percentile {:.1%}, highest {:.1%}".format(*worst)


def check_pondering(report: dict, foreign: set[str]) -> None:
    """An early bestmove breaks the protocol, and one that is played costs no time."""
    for figures in report.get("pondering") or []:
        if figures["engine"] not in foreign and figures["early_bestmoves"]:
            raise Refused(f"void: {figures['engine']} sent {figures['early_bestmoves']} bestmove(s) while pondering")
