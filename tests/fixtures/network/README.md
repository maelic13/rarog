# Network fixtures: small networks and their vectors

Networks of width 32 and the values they must give, which hold every
implementation of the network's arithmetic to the same integers.
`tools/netref.py` writes the vectors and all but one of the networks, and its
docstring describes both formats.
`.gitattributes` keeps them byte-exact; a network's name is the first twelve
hexadecimal digits of its SHA-256.

| File | What it is |
|---|---|
| `3e91457d6d2f.net` | random values over the range of a trained network, K = 400 |
| `caa8ac6e5ef7.net` | the largest sums and products that fit 32 bits, reached from 26 men up; accumulators of 32,767 and -32,767 at 32 men; K = 255 |
| `c387ed66c3d3.net` | output weights as large as the file can hold: valid, and wrong in 32 bits; the same accumulators; K = 4,096 |
| `f63886da4092.net` | an untrained network that the trainer wrote, with noise from the seed 20261227 on every tensor; it holds the readers to the trainer's own layout; K = 400 |
| `vectors.tsv` | positions with the output used, the active inputs of both sides and each network's value |

The values are the arithmetic's own: nothing has held them inside the range of
the search's scores.

```
python tools/netref.py write-net --kind random --seed 1 --out-dir tests/fixtures/network
python tools/netref.py write-net --kind edge32 --seed 2 --out-dir tests/fixtures/network
python tools/netref.py write-net --kind edge64 --seed 3 --out-dir tests/fixtures/network
rarog-trainer export --width 32 --scale 400 --seed 20261227 --perturb --out-dir tests/fixtures/network
cd tests/fixtures/network
python ../../../tools/netref.py vectors 3e91457d6d2f.net caa8ac6e5ef7.net c387ed66c3d3.net f63886da4092.net --out vectors.tsv
```

`tools/trainer/README.md` says how `rarog-trainer` is built. A network added
here needs the last command run again with its name.
