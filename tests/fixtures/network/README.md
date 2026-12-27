# Network fixtures: small networks and their vectors

Networks of width 32 and the values they must give, which hold every
implementation of the network's arithmetic to the same integers.
`tools/netref.py` writes them and its docstring describes both formats.
`.gitattributes` keeps them byte-exact; a network's name is the first twelve
hexadecimal digits of its SHA-256.

| File | What it is |
|---|---|
| `3e91457d6d2f.net` | random values over the range of a trained network, K = 400 |
| `caa8ac6e5ef7.net` | the largest sums and products that fit 32 bits, reached from 26 men up; accumulators of 32,767 and -32,767 at 32 men; K = 255 |
| `c387ed66c3d3.net` | output weights as large as the file can hold: valid, and wrong in 32 bits; the same accumulators; K = 4,096 |
| `vectors.tsv` | positions with the output used, the active inputs of both sides and each network's value |

The values are the arithmetic's own: nothing has held them inside the range of
the search's scores.

```
python tools/netref.py write-net --kind random --seed 1 --out-dir tests/fixtures/network
python tools/netref.py write-net --kind edge32 --seed 2 --out-dir tests/fixtures/network
python tools/netref.py write-net --kind edge64 --seed 3 --out-dir tests/fixtures/network
cd tests/fixtures/network
python ../../../tools/netref.py vectors 3e91457d6d2f.net caa8ac6e5ef7.net c387ed66c3d3.net --out vectors.tsv
```
