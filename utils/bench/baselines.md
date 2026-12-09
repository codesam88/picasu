# Benchmark baselines

## Run environment

Host and build of the recorded runs, printed once from the earliest run after
checking every run agrees on host, CPU, memory and git identity; clock
frequency and load are not compared. `16n` client counts are resolved from the
recorded CPU count.

- **host**: codex (7.0.0-38-generic)
- **CPU**: Intel(R) Core(TM) i9-9980HK CPU @ 2.40GHz, 8 cores, 2400/2400 MHz,
  governor powersave, turbo disabled
- **memory**: 63 GiB
- **load average (1/5/15 min)**: 0.85/3.88/4.17 at start, 6.45/6.46/5.41 at
  end
- **git**: perf/baseline-with-grants-reddb5 @ b88f90c831e9
- **captured**: 2026-12-09T02:42:20+00:00 to 2026-12-09T03:10:43+00:00

## Terms

- **p50**: median of the pooled samples for that condition.
- **p95**: 95th percentile of the same pooled samples.
- **max**: largest observed sample.
- **± CI**: half the width of the seeded 95% bootstrap interval, shown next to
  p50 only; `±n/a` means fewer than two samples.
- **background**: `idle` (no scan, server settled) or `scan` (an album scan is
  running).
- **foreground**: the access being timed (read, edit, thumbnail, scroll,
  upload, storm).
- **profile**: the execution cell that produces the foreground samples; storm
  profiles also name the kind and client count.
- **peak VMM**: process memory high-water mark, shown in MB like the store
  sizes.

## Measurement validity

One row per load profile with the at-rest and scanning measurements side by
side. `accesses` is the number of timed foreground operations pooled for that
background — every probe request, every storm op, or every uploaded file — and
is the sample count the percentiles rest on. `invalid` counts measurement
phases that their guard rejected — a probe round, warmup or storm run whose
server state at start or end was not the one the cell claims (the scan
finished early, or was still running in an idle cell), or whose status
counters could not be read — and those phases are not pooled; the recorded
reasons are the cell's `phase_invalid_reasons` field in `baselines.tsv`.
`failed` counts operations that did not return 200. A cell whose rejections
exceed 10% of its measured probe rounds — the only phase a guard can reject
without failing the cell at runtime — or that recorded any failed operation is
suspect: the renderer prints a WARNING to stderr, and the validity table
reports the cell either way.

### 100 images

| profile         | idle accesses | idle invalid | idle failed | scan accesses | scan invalid | scan failed |
| :-------------- | ------------: | -----------: | ----------: | ------------: | -----------: | ----------: |
| probe           |            24 |          n/a |         n/a |           563 |            1 |         n/a |
| storm-read-8    |            80 |            0 |           0 |         12492 |            0 |           0 |
| storm-read-16n  |          1280 |            0 |           0 |         17006 |            0 |           0 |
| storm-thumb-8   |            80 |            0 |           0 |         11488 |            0 |           0 |
| storm-thumb-16n |          1280 |            0 |           0 |         19194 |            0 |           0 |
| storm-edit-8    |            80 |            0 |           0 |         12853 |            0 |           0 |
| storm-edit-16n  |          1280 |            0 |           0 |         16828 |            0 |           0 |
| upload-loop     |            20 |            0 |         n/a |            20 |            0 |         n/a |

### 200 images

| profile         | idle accesses | idle invalid | idle failed | scan accesses | scan invalid | scan failed |
| :-------------- | ------------: | -----------: | ----------: | ------------: | -----------: | ----------: |
| probe           |            24 |          n/a |         n/a |           560 |            0 |         n/a |
| storm-read-8    |            80 |            0 |           0 |         24420 |            0 |           0 |
| storm-read-16n  |          1280 |            0 |           0 |         31674 |            0 |           0 |
| storm-thumb-8   |            80 |            0 |           0 |         21751 |            0 |           0 |
| storm-thumb-16n |          1280 |            0 |           0 |         34631 |            0 |           0 |
| storm-edit-8    |            80 |            0 |           0 |         25791 |            0 |           0 |
| storm-edit-16n  |          1280 |            0 |           0 |         34640 |            0 |           0 |
| upload-loop     |            20 |            0 |         n/a |            20 |            0 |         n/a |

## Foreground latency

One row per load profile: the access, its probe or storm client count, and its
upload phase. The at-rest (`idle`) and during-scan (`scan`) measurements sit
side by side; the difference between them is the indexing-contention cost.

### 100 images

| profile           | idle p50 ms ± CI |    p95 |    max | scan p50 ms ± CI |     p95 |     max |
| :---------------- | :--------------- | -----: | -----: | :--------------- | ------: | ------: |
| probe-read        | 5.3 ±0.1         |    5.5 |    5.5 | 1.0 ±0.6         |     7.2 |    10.5 |
| storm-read-8      | 1.9 ±0.1         |    4.0 |    5.5 | 3.3 ±0.1         |    13.7 |   113.9 |
| storm-read-16n    | 1.9 ±0.1         |    6.8 |   41.0 | 3.8 ±0.1         |    81.8 |   270.7 |
| probe-edit        | 2.0 ±0.1         |    2.1 |    2.1 | 1.4 ±0.1         |     2.4 |     4.3 |
| storm-edit-8      | 2.6 ±0.2         |    4.0 |    5.5 | 4.7 ±0.1         |    13.4 |    34.1 |
| storm-edit-16n    | 3.4 ±0.2         |    8.0 |   19.2 | 4.6 ±0.1         |    16.8 |    79.9 |
| probe-thumb       | 1.8 ±0.2         |    2.1 |    2.1 | 1.4 ±0.4         |    11.9 |    19.9 |
| storm-thumb-8     | 1.9 ±0.2         |    3.1 |    4.8 | 6.2 ±0.1         |    15.6 |    44.1 |
| storm-thumb-16n   | 1.9 ±0.1         |   10.5 |   60.0 | 10.0 ±0.2        |    43.6 |   167.2 |
| probe-scroll-bar  | 1.1 ±n/a         |    1.1 |    1.1 | 0.7 ±0.1         |     1.3 |     2.6 |
| probe-scroll-rows | 1.4 ±0.2         |    1.5 |    1.5 | 0.8 ±0.1         |     2.9 |     3.9 |
| probe-scroll-data | 2.2 ±0.7         |    2.7 |    2.8 | 1.8 ±0.4         |     5.9 |     8.9 |
| upload-submit     | 11.5 ±1.8        |   16.1 |   37.0 | 5.0 ±1.2         |    51.2 |    54.0 |
| upload-visible    | 2486.5 ±1.5      | 2496.1 | 2517.0 | 15016.5 ±728.0   | 16317.5 | 16518.0 |

### 200 images

| profile           | idle p50 ms ± CI |    p95 |    max | scan p50 ms ± CI |     p95 |     max |
| :---------------- | :--------------- | -----: | -----: | :--------------- | ------: | ------: |
| probe-read        | 6.6 ±0.6         |    7.3 |    7.4 | 1.6 ±1.0         |    10.0 |    13.5 |
| storm-read-8      | 2.4 ±0.2         |    4.9 |    5.3 | 3.4 ±0.0         |    16.4 |   177.8 |
| storm-read-16n    | 2.4 ±0.1         |  219.2 |  265.0 | 4.9 ±0.1         |   264.7 |  1589.8 |
| probe-edit        | 1.3 ±0.1         |    1.4 |    1.4 | 1.4 ±0.2         |     3.2 |     4.3 |
| storm-edit-8      | 4.3 ±0.6         |    8.8 |   11.3 | 4.7 ±0.0         |    13.1 |    38.6 |
| storm-edit-16n    | 4.0 ±0.1         |    7.8 |   12.5 | 4.7 ±0.0         |    17.3 |    74.7 |
| probe-thumb       | 0.9 ±0.0         |    0.9 |    0.9 | 2.3 ±0.9         |    12.4 |    16.9 |
| storm-thumb-8     | 2.2 ±0.2         |    4.5 |    7.3 | 6.6 ±0.1         |    14.2 |    46.7 |
| storm-thumb-16n   | 2.8 ±0.1         |    6.2 |   27.0 | 11.2 ±0.2        |    58.7 |   240.5 |
| probe-scroll-bar  | 0.8 ±n/a         |    0.8 |    0.8 | 0.7 ±0.1         |     1.8 |     1.9 |
| probe-scroll-rows | 0.7 ±0.0         |    0.8 |    0.8 | 0.8 ±0.1         |     3.9 |     5.0 |
| probe-scroll-data | 2.0 ±1.0         |    2.8 |    2.8 | 1.9 ±0.5         |     5.0 |     9.1 |
| upload-submit     | 11.0 ±3.2        |   17.6 |   47.0 | 4.0 ±0.2         |    12.1 |    13.0 |
| upload-visible    | 2525.0 ±6.0      | 2536.1 | 2576.0 | 25854.0 ±880.8   | 27171.0 | 27171.0 |

## Scan time

Wall clock of the populate scan and the resulting ingest rate for a few load
profiles, one column per image count. The no-load row is the median populate
scan of the idle-storm cells, which scan with no foreground traffic; the storm
rows add the named client load; the upload row adds a serial upload loop
(submit, then poll visibility). Each cell contributes one scan wall, so treat
small differences between rows as noise.

| load profile    |         100 images |         200 images |
| :-------------- | -----------------: | -----------------: |
| no-load         | 11.5 s (8.7 img/s) | 21.6 s (9.3 img/s) |
| storm-read-8    | 12.5 s (8.0 img/s) | 23.9 s (8.4 img/s) |
| storm-read-16n  | 13.5 s (7.4 img/s) | 28.1 s (7.1 img/s) |
| storm-thumb-8   | 12.6 s (7.9 img/s) | 22.5 s (8.9 img/s) |
| storm-thumb-16n | 14.1 s (7.1 img/s) | 25.2 s (7.9 img/s) |
| storm-edit-8    | 12.6 s (7.9 img/s) | 24.3 s (8.2 img/s) |
| storm-edit-16n  | 13.2 s (7.6 img/s) | 26.0 s (7.7 img/s) |
| upload-loop     | 13.7 s (7.3 img/s) | 26.1 s (7.7 img/s) |

## Memory and storage footprint

Peak process memory and store sizes at the end of each cell, one table per
metric with profile rows and image-count columns, rows in a fixed profile
order. All values are in MB. Footprint is expected to be broadly consistent
across access types at the same image count; a large outlier marks a possible
bottleneck or an optimization target, and growth with image count that
outpaces the library size is likewise worth investigating.

| profile              | peak VMM (100) | peak VMM (200) |
| :------------------- | -------------: | -------------: |
| idle-storm-edit-16n  |          385.7 |          386.0 |
| idle-storm-edit-8    |          384.9 |          385.9 |
| idle-storm-read-16n  |          384.9 |          386.1 |
| idle-storm-read-8    |          385.1 |          385.7 |
| idle-storm-thumb-16n |          384.6 |          386.2 |
| idle-storm-thumb-8   |          384.7 |          386.1 |
| idle-upload          |          389.0 |          392.7 |
| probe                |          390.3 |          391.6 |
| scan-storm-edit-16n  |          401.5 |          406.7 |
| scan-storm-edit-8    |          392.3 |          393.4 |
| scan-storm-read-16n  |          449.7 |          619.2 |
| scan-storm-read-8    |          403.0 |          440.6 |
| scan-storm-thumb-16n |          397.1 |          400.1 |
| scan-storm-thumb-8   |          390.1 |          391.3 |
| scan-upload          |          706.4 |          747.0 |

| profile              | thumb (100) | thumb (200) |
| :------------------- | ----------: | ----------: |
| idle-storm-edit-16n  |         0.7 |         1.4 |
| idle-storm-edit-8    |         0.7 |         1.4 |
| idle-storm-read-16n  |         0.7 |         1.4 |
| idle-storm-read-8    |         0.7 |         1.4 |
| idle-storm-thumb-16n |         0.7 |         1.4 |
| idle-storm-thumb-8   |         0.7 |         1.4 |
| idle-upload          |         0.9 |         1.6 |
| probe                |         0.7 |         1.4 |
| scan-storm-edit-16n  |         0.7 |         1.4 |
| scan-storm-edit-8    |         0.7 |         1.4 |
| scan-storm-read-16n  |         0.7 |         1.4 |
| scan-storm-read-8    |         0.7 |         1.4 |
| scan-storm-thumb-16n |         0.7 |         1.4 |
| scan-storm-thumb-8   |         0.7 |         1.4 |
| scan-upload          |         0.9 |         1.6 |

| profile              | preview (100) | preview (200) |
| :------------------- | ------------: | ------------: |
| idle-storm-edit-16n  |           6.0 |          11.9 |
| idle-storm-edit-8    |           6.0 |          11.9 |
| idle-storm-read-16n  |           6.0 |          11.9 |
| idle-storm-read-8    |           6.0 |          11.9 |
| idle-storm-thumb-16n |           6.0 |          11.9 |
| idle-storm-thumb-8   |           6.0 |          11.9 |
| idle-upload          |           7.2 |          13.1 |
| probe                |           6.0 |          11.9 |
| scan-storm-edit-16n  |           6.0 |          11.9 |
| scan-storm-edit-8    |           6.0 |          11.9 |
| scan-storm-read-16n  |           6.0 |          11.9 |
| scan-storm-read-8    |           6.0 |          11.9 |
| scan-storm-thumb-16n |           6.0 |          11.9 |
| scan-storm-thumb-8   |           6.0 |          11.9 |
| scan-upload          |           7.2 |          13.1 |

| profile              | index DB (100) | index DB (200) |
| :------------------- | -------------: | -------------: |
| idle-storm-edit-16n  |            0.6 |            1.1 |
| idle-storm-edit-8    |            0.6 |            1.1 |
| idle-storm-read-16n  |            0.6 |            1.1 |
| idle-storm-read-8    |            0.6 |            1.1 |
| idle-storm-thumb-16n |            0.6 |            1.1 |
| idle-storm-thumb-8   |            0.6 |            1.1 |
| idle-upload          |            0.6 |            1.1 |
| probe                |            0.4 |            0.9 |
| scan-storm-edit-16n  |            0.4 |            0.8 |
| scan-storm-edit-8    |            0.5 |            0.6 |
| scan-storm-read-16n  |            0.6 |            1.1 |
| scan-storm-read-8    |            0.6 |            1.1 |
| scan-storm-thumb-16n |            0.6 |            1.1 |
| scan-storm-thumb-8   |            0.6 |            1.1 |
| scan-upload          |            0.8 |            0.9 |

| profile              | temp (100) | temp (200) |
| :------------------- | ---------: | ---------: |
| idle-storm-edit-16n  |        0.1 |        0.1 |
| idle-storm-edit-8    |        0.1 |        0.1 |
| idle-storm-read-16n  |        1.1 |       17.8 |
| idle-storm-read-8    |        0.1 |        0.1 |
| idle-storm-thumb-16n |        0.1 |        0.1 |
| idle-storm-thumb-8   |        0.1 |        0.1 |
| idle-upload          |        1.1 |        2.2 |
| probe                |        0.6 |        0.6 |
| scan-storm-edit-16n  |        0.1 |        0.1 |
| scan-storm-edit-8    |        0.1 |        0.1 |
| scan-storm-read-16n  |       35.7 |      285.2 |
| scan-storm-read-8    |       17.8 |       71.3 |
| scan-storm-thumb-16n |        0.1 |        0.1 |
| scan-storm-thumb-8   |        0.1 |        0.1 |
| scan-upload          |        1.1 |        4.5 |

| profile              | cache (100) | cache (200) |
| :------------------- | ----------: | ----------: |
| idle-storm-edit-16n  |         0.1 |         0.1 |
| idle-storm-edit-8    |         0.1 |         0.1 |
| idle-storm-read-16n  |         0.1 |         0.1 |
| idle-storm-read-8    |         0.1 |         0.1 |
| idle-storm-thumb-16n |         0.1 |         0.1 |
| idle-storm-thumb-8   |         0.1 |         0.1 |
| idle-upload          |         0.3 |         0.6 |
| probe                |         0.3 |         0.3 |
| scan-storm-edit-16n  |         0.1 |         0.1 |
| scan-storm-edit-8    |         0.1 |         0.1 |
| scan-storm-read-16n  |         0.6 |         1.7 |
| scan-storm-read-8    |         0.8 |         1.1 |
| scan-storm-thumb-16n |         0.1 |         0.1 |
| scan-storm-thumb-8   |         0.1 |         0.1 |
| scan-upload          |         0.3 |         0.6 |
