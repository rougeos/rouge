# What the paid runner has cost

Every paid run, added after it ends, whatever its result. [guard.py](guard.py) reads this table: it refuses a paid job that, run to its time limit, could take the sum since 2027-01-01 over $100 before 2027-02-01 (the owner, 2027-01-01). Billed minutes are each job's, rounded up.

| Date | Run | Job | Minutes | Dollars | Sum |
| --- | --- | --- | ---: | ---: | ---: |
| 2027-01-01 | 53059132943 | x64 build and rebuilds, failed (T2736) | 36 | 5.83 | 5.83 |
| 2027-01-01 | 53070578835 | x64 build and rebuilds (T2736) | 67 | 10.85 | 16.68 |
| 2027-01-01 | 53078572047 | arm64 build and rebuilds (T2736) | 64 | 10.37 | 27.05 |
| 2027-01-01 | 53085448354 | x64 second build (T2736) | 52 | 8.42 | 35.47 |
| 2027-01-01 | 53091175155 | arm64 second build (T2736) | 49 | 7.94 | 43.41 |
| 2027-01-01 | 53218447951 | x64 keep (T3001) | 53 | 8.59 | 52.00 |
| 2027-01-02 | 53229450039 | x64 go-on, one source file (T3001) | 9 | 1.46 | 53.46 |
