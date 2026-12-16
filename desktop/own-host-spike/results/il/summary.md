| | own-r1 | rune-r1 | own-r2 | rune-r2 |
| --- | --- | --- | --- | --- |
| CPU to React's first frame, min (ms) | 100 | 117 | 80 | 95 |
| CPU to React's first frame, median (ms) | 109 | 123 | 90 | 108 |
| Wall to React's first frame, min (ms) | 92.5 | 115.5 | 100.3 | 59.0 |
| Wall to React's first frame, median (ms) | 110.5 | 141.1 | 109.2 | 72.2 |
| Memory, one app 800x600 (PSS kB) | 102 MB | 141 MB | 103 MB | 142 MB |
| Second app 800x600 (kB) | 51 MB | 72 MB | 51 MB | 73 MB |
| Memory, one app 1920x1080 (PSS kB) | 123 MB | 156 MB | 124 MB | 154 MB |
| Second app 1920x1080 (kB) | 77 MB | 89 MB | 70 MB | 87 MB |
| One-row change in 1,000: write to frame, median (ms) | 10.55 | 10.7 | 5.9 | 4.35 |
|   process CPU, median (ms) | 11.9 | 9.85 | 6.300000000000001 | 4.55 |
|   React commit (ms) | 0.2125 | 0.1075 | 0.1005 | 0.1345 |
|   host: apply ops (us) | 34.1875 | 22.5205 | 17.458 | 13.875499999999999 |
|   host: style + layout (Rune: view) (us) | 3458.77 | 1596.4375 | 1605.0415 | 852.7085 |
|   host thread CPU (ms) | 6.82 | 6.82 | 3.86 | 2.92 |
| Task toggle: write to frame, median (ms) | 8.3 | 2.8 | 4.2 | 1.5 |
|   process CPU, median (ms) | 8.0 | 2.7 | 3.7 | 1.5 |
| Click to new pixels, median (ms) | 22.6 | 3.8499999999999996 | 11.5 | 2.9 |
| Click to new pixels, worst of 30 (ms) | 30.2 | 8.0 | 76.5 | 11.3 |
|   counter after 30 clicks | Count: 30 | Count: 30 | Count: 30 | Count: 30 |
| 200 characters typed: lost | 0 | 0 | 0 | 0 |
|   React state matches | True | True | True | True |
| Idle CPU (%) | 0.01 | 0.0 | 0.0 | 0.01 |
| Idle wake-ups per second | 1.9 | 4.2 | 2.0 | 4.2 |
