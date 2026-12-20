import os
import sys

import numpy as np
from numpy.polynomial import chebyshev

BODIES = [
    ("chiron", "Chiron", "2060", 512, 9),
    ("ceres", "Ceres", "1", 512, 11),
    ("pallas", "Pallas", "2", 384, 11),
    ("juno", "Juno", "3", 384, 11),
    ("vesta", "Vesta", "4", 512, 11),
]
COVER = (2409542.5 - 1.0, 2488069.5 + 1.0)
SUPPORTED = (2409541.25, 2488070.0)
PER_LINE = 16
HELD_OUT_EVERY = 4


def read_vectors(path):
    rows, header, inside = [], [], False
    with open(path, encoding="ascii") as f:
        for line in f:
            if line.startswith("$$SOE"):
                inside = True
            elif line.startswith("$$EOE"):
                break
            elif inside:
                parts = [p.strip() for p in line.split(",")]
                rows.append([float(parts[0])] + [float(p) for p in parts[2:8]])
            else:
                header.append(line.rstrip())
    return np.array(rows), header


def solution(header):
    target = next(line for line in header if line.startswith("Target body name"))
    record = next(line for line in header if line.startswith("Rec #"))
    source = target.split("{source:")[1].split("}")[0].strip()
    date = record.split("Soln.date:")[1].split()[0]
    return f"{source}, solution {date}"


def fit(nodes, start, length, degree, count):
    h = length / 2
    segments = []
    for index in range(count):
        a = start + index * length
        b = a + length
        mask = (nodes[:, 0] >= a - 1e-9) & (nodes[:, 0] <= b + 1e-9)
        x = 2 * (nodes[mask, 0] - a) / length - 1
        values = chebyshev.chebvander(x, degree)
        slopes = np.zeros_like(values)
        for k in range(degree + 1):
            unit = np.zeros(degree + 1)
            unit[k] = 1
            slopes[:, k] = chebyshev.chebval(x, chebyshev.chebder(unit))
        system = np.vstack([values, slopes])
        axes = []
        for axis in range(3):
            target = np.concatenate([nodes[mask, 1 + axis], nodes[mask, 4 + axis] * h])
            coefficients, *_ = np.linalg.lstsq(system, target, rcond=None)
            axes.append(coefficients)
        segments.append(np.array(axes, dtype=np.float32))
    return segments


def evaluate(segments, start, length, jd):
    index = min(int((jd - start) // length), len(segments) - 1)
    x = 2 * (jd - (start + index * length)) / length - 1
    table = segments[index].astype(np.float64)
    return np.array([chebyshev.chebval(x, table[axis]) for axis in range(3)])


def f32_text(value):
    return np.format_float_scientific(np.float32(value), unique=True, trim="-")


def write_table(path, body, name, designation, provenance, start, length, degree, segments):
    numbers = [f32_text(c) for segment in segments for axis in segment for c in axis]
    lines = [
        "use super::ChebyshevTable;",
        "",
        "pub static TABLE: ChebyshevTable = ChebyshevTable {",
        f"    start_jd_tdb: {start:.1f},",
        f"    segment_days: {length:.1f},",
        f"    degree: {degree},",
        f"    segments: {len(segments)},",
        "    coefficients: &COEFFICIENTS,",
        "};",
        "",
        "#[rustfmt::skip]",
        f"static COEFFICIENTS: [f32; {len(numbers)}] = [",
    ]
    for at in range(0, len(numbers), PER_LINE):
        lines.append("    " + ", ".join(numbers[at:at + PER_LINE]) + ",")
    lines.append("];")
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(lines) + "\n")
    return len(lines)


def observer_rows(path):
    rows, inside = [], False
    with open(path, encoding="ascii") as f:
        for line in f:
            if line.startswith("$$SOE"):
                inside = True
            elif line.startswith("$$EOE"):
                break
            elif inside:
                parts = [p.strip() for p in line.split(",")]
                rows.append((parts[0], parts[3], parts[5], parts[6]))
    return rows


def julian_day(label):
    months = "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec".split()
    date, clock = label.split()
    year, month, day = date.split("-")
    y, m, d = int(year), months.index(month) + 1, int(day)
    hours, minutes = (int(p) for p in clock.split(":"))
    if m <= 2:
        y, m = y - 1, m + 12
    a = y // 100
    b = 2 - a + a // 4
    jd = int(365.25 * (y + 4716)) + int(30.6001 * (m + 1)) + d + b - 1524.5
    return jd + (hours + minutes / 60) / 24


def main():
    downloads = sys.argv[1]
    held_out = ["# Turquet minor-body held-out vectors",
                "# oracle: NASA/JPL Horizons heliocentric ICRF state vectors; never used by the fit",
                "# columns: body, jd_tdb, x, y, z (AU)"]
    observed = ["# Turquet minor-body cohort",
                "# oracle: NASA/JPL Horizons observer quantities 20 and 31, geocentric, TT",
                "# cohort: 1885..2099 at 149 day steps",
                "# columns: body, jde_tt, longitude, latitude (degrees, ecliptic of date), delta (AU)"]
    for body, name, designation, length, degree in BODIES:
        data, header = read_vectors(os.path.join(downloads, f"vectors-{body}", "horizons.txt"))
        provenance = solution(header)
        nodes, between = data[::2], data[1::2]
        start = nodes[nodes[:, 0] <= COVER[0], 0].max()
        count = int(np.ceil((COVER[1] - start) / length))
        assert start + count * length <= nodes[-1, 0], body
        segments = fit(nodes, start, length, degree, count)
        worst = 0.0
        for row in between:
            if start <= row[0] <= start + count * length:
                worst = max(worst, float(np.max(np.abs(evaluate(segments, start, length, row[0]) - row[1:4]))))
        lines = write_table(os.path.join("src", "minor_body", f"{body}.rs"), body, name,
                            designation, provenance, start, length, degree, segments)
        print(f"{body}: {provenance}; {count} segments, held-out worst {worst:.2e} AU, {lines} lines")
        held_out.append(f"# {body}: {provenance}; held-out worst at fit time {worst:.2e} AU")
        for row in between[::HELD_OUT_EVERY]:
            if SUPPORTED[0] <= row[0] <= SUPPORTED[1]:
                held_out.append(f"{body}\t{row[0]:.1f}\t{float(row[1])!r}\t{float(row[2])!r}\t{float(row[3])!r}")
        for label, delta, longitude, latitude in observer_rows(
                os.path.join(downloads, f"observer-{body}", "horizons.txt")):
            observed.append(f"{body}\t{julian_day(label):.1f}\t{longitude}\t{latitude}\t{delta}")
    for name, lines in (("minor_bodies_held_out.tsv", held_out), ("minor_bodies_horizons.tsv", observed)):
        with open(os.path.join("tests", "vectors", name), "w", encoding="utf-8", newline="\n") as f:
            f.write("\n".join(lines) + "\n")


main()
