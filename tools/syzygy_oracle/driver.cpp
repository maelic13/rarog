// Stockfish's tablebase prober as a second answer key for Rarog's, and as an
// arm of the probe-rate read. Rarog's own file: oracle.py links it against a
// Stockfish revision that is never tracked here.
//
//   driver check <SyzygyPath> <file>...   compare answers
//   driver rate <SyzygyPath> <file>       time the probes, one thread
//
// A file holds one position a line, `<fen>;<wdl>;<dtz>`: Rarog's answers for
// the side to move, WDL from -2 to 2 and the distance to zeroing in plies. The
// probe bench adds a last line, `sums;<results>;<lists>`: over every move of
// every position, the sum of the results after it and of its distances.

#include <algorithm>
#include <chrono>
#include <cstdio>
#include <cstdlib>
#include <fstream>
#include <iostream>
#include <memory>
#include <string>
#include <utility>
#include <vector>

#include "movegen.h"
#include "position.h"
#include "syzygy/tbprobe.h"

namespace TB = Stockfish::Tablebases;
using Stockfish::Position;
using MoveList = Stockfish::MoveList<Stockfish::ALL>;

namespace {

struct Row {
    std::string fen;
    int         wdl, dtz;
};

bool read_row(std::istream& in, Row& row) {
    std::string line;
    if (!std::getline(in, line))
        return false;
    const auto dtz = line.rfind(';');
    const auto wdl = dtz == std::string::npos ? dtz : line.rfind(';', dtz - 1);
    if (wdl == std::string::npos) {
        std::cerr << "not a position line: " << line << std::endl;
        std::exit(2);
    }
    row = {line.substr(0, wdl), std::atoi(line.c_str() + wdl + 1),
           std::atoi(line.c_str() + dtz + 1)};
    return true;
}

void set(Position& pos, const std::string& fen) {
    if (pos.set(fen, false)) {
        std::cerr << "refused position: " << fen << std::endl;
        std::exit(2);
    }
}

int check(int count, char** files) {
    auto      pos  = std::make_unique<Position>();
    long long rows = 0, passant = 0, wrong = 0, failed = 0;
    for (int i = 0; i < count; ++i) {
        std::ifstream in(files[i]);
        if (!in) {
            std::cerr << "cannot read " << files[i] << std::endl;
            return 2;
        }
        Row row;
        while (read_row(in, row) && row.fen != "sums") {
            set(*pos, row.fen);
            passant += pos->ep_square() != Stockfish::SQ_NONE;
            TB::ProbeState wdl_state, dtz_state;
            const int      wdl = TB::probe_wdl(*pos, &wdl_state);
            const int      dtz = TB::probe_dtz(*pos, &dtz_state);
            ++rows;
            // Without some table it may have no distance where Rarog has one.
            const bool no_distance = dtz_state == TB::FAIL;
            failed += no_distance;
            if (wdl_state == TB::FAIL || wdl != row.wdl || (!no_distance && dtz != row.dtz)) {
                ++wrong;
                std::cout << "DIFFERENCE " << row.fen << ": Rarog " << row.wdl << " " << row.dtz
                          << ", Stockfish " << wdl << " " << dtz
                          << (wdl_state == TB::FAIL ? " (no result)" : "") << "\n";
            }
        }
    }
    std::cout << "positions " << rows << ", en passant " << passant << ", differences " << wrong
              << ", without a distance " << failed << std::endl;
    return wrong != 0;
}

using Clock = std::chrono::steady_clock;

double seconds_since(Clock::time_point start) {
    return std::chrono::duration<double>(Clock::now() - start).count();
}

// The distance of the move that led to `pos`, counted from the position before,
// for the side that made it: what the bench's lists hold.
int last_move_distance(Position& pos) {
    TB::ProbeState state;
    if (pos.rule50_count() == 0) {
        static constexpr int Zeroing[] = {-1, -101, 0, 101, 1};
        return Zeroing[2 - int(TB::probe_wdl(pos, &state))];
    }
    if (pos.checkers() && MoveList(pos).size() == 0)
        return 1;
    const int after = -TB::probe_dtz(pos, &state);
    return after + (after > 0) - (after < 0);
}

struct Root {
    std::unique_ptr<Position>    pos;
    std::vector<Stockfish::Move> moves;
};

int rate(const char* file) {
    std::ifstream     in(file);
    std::vector<Root> roots;
    Row               row;
    std::size_t       moves = 0;
    bool              sums  = false;
    while (!sums && read_row(in, row)) {
        if ((sums = row.fen == "sums"))
            break;
        Root root{std::make_unique<Position>(), {}};
        set(*root.pos, row.fen);
        for (const auto move : MoveList(*root.pos))
            root.moves.push_back(move);
        moves += root.moves.size();
        roots.push_back(std::move(root));
    }
    if (!sums) {
        std::cerr << "not a file of the probe bench: " << file << std::endl;
        return 2;
    }

    // The bench's estimator: a warm-up, eleven samples of 150 ms, the median
    // and the median absolute deviation, as seconds a pass.
    const auto median = [](std::vector<double> v) {
        std::sort(v.begin(), v.end());
        return v[v.size() / 2];
    };
    const auto measure = [&](const char* label, auto ask) {
        long long  first = 0;
        const auto pass  = [&] {
            long long sum = 0;
            for (auto& [pos, list] : roots)
                for (const auto move : list) {
                    pos->do_move(move);
                    sum += ask(*pos);
                    pos->undo_move(move);
                }
            return sum;
        };
        for (const auto start = Clock::now(); seconds_since(start) < 0.3;)
            first = pass();
        std::vector<double> times;
        for (int sample = 0; sample < 11; ++sample) {
            int        passes = 0;
            const auto start  = Clock::now();
            while (seconds_since(start) < 0.15) {
                if (pass() != first) {
                    std::cerr << label << ": the sum changes" << std::endl;
                    std::exit(1);
                }
                ++passes;
            }
            times.push_back(seconds_since(start) / passes);
        }
        const double middle = median(times);
        for (double& t : times)
            t = std::abs(t - middle);
        std::printf("%-18s MAD %5.2f%%\n", label, 100 * median(times) / middle);
        return std::pair{middle, first};
    };
    const auto expect = [](const char* label, long long sum, long long expected) {
        if (sum != expected) {
            std::cerr << label << ": the sum is " << sum << ", Rarog's " << expected << std::endl;
            std::exit(1);
        }
    };

    // The moves alone, which the net rate of results leaves out.
    const double idle = measure("moves alone", [](Position& pos) {
        return pos.checkers() != 0;
    }).first;
    const auto [results, result_sum] = measure("results", [](Position& pos) {
        TB::ProbeState state;
        return int(TB::probe_wdl(pos, &state));
    });
    expect("results", result_sum, row.wdl);
    const auto [lists, list_sum] = measure("lists", last_move_distance);
    expect("lists", list_sum, row.dtz);
    std::printf("roots %zu, moves %zu\n", roots.size(), moves);
    std::printf("moves alone a second  %14.0f\n", double(moves) / idle);
    std::printf("results a second      %14.0f  net %14.0f\n", double(moves) / results,
                double(moves) / (results - idle));
    std::printf("lists a second        %14.0f\n", double(roots.size()) / lists);
    return 0;
}

}  // namespace

int main(int argc, char** argv) {
    const std::string mode = argc > 3 ? argv[1] : "";
    if (mode != "check" && mode != "rate") {
        std::cerr << "usage: driver check|rate <SyzygyPath> <file>..." << std::endl;
        return 2;
    }
    TB::init(argv[2]);
    if (TB::MaxCardinality == 0)
        return 2;
    return mode == "check" ? check(argc - 3, argv + 3) : rate(argv[3]);
}
