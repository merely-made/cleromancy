"""Write Turquet's star catalogue from the Yale Bright Star Catalogue.

Usage: python -I build_bsc5.py <catalog.gz> <IAU-CSN.txt> <fetched date> data/stars/bsc5.tsv

<catalog.gz> is https://vizier.cfa.harvard.edu/ftp/cats/V/50/catalog.gz (the
CDS host answered 404 on 2026-12-09); <IAU-CSN.txt> is the WGSN table of
2022-04-04.

Reads VizieR V/50 `catalog` (fixed width, ReadMe byte layout) and the IAU
Catalog of Star Names, keeps stars to visual magnitude 5.00 (D5), and
names each by its IAU name where the IAU table gives an HR number.
"""

import gzip
import sys

MAG_LIMIT = 5.00
COLUMNS = "number\tname\tra_deg\tdec_deg\tpm_ra_cosdec_mas_yr\tpm_dec_mas_yr\tparallax_mas\tradial_velocity_km_s\tmagnitude"


def field(line, first, last):
    """Bytes first..last, 1-based inclusive, as in the ReadMe."""
    return line[first - 1:last].strip()


def iau_names(path):
    names = {}
    with open(path, encoding="utf-8") as text:
        for raw in text:
            line = raw.rstrip("\r\n")
            if not line or line[0] in "#$":
                continue
            cells = line.split()
            # Name/ASCII may hold spaces ("Deneb Algedi"); the designation
            # follows the repeated name.  Find "HR <n>" among the cells.
            for at in range(len(cells) - 1):
                if cells[at] == "HR" and cells[at + 1].isdigit():
                    width = at // 2
                    name = " ".join(cells[:width])
                    number = int(cells[at + 1])
                    if number in names and names[number] != name:
                        sys.exit(f"two IAU names for HR {number}")
                    names[number] = name
                    break
    return names


def rows(path, names):
    with gzip.open(path, "rt", encoding="ascii") as text:
        for raw in text:
            line = raw.rstrip("\r\n").ljust(197)
            number = int(field(line, 1, 4))
            if not field(line, 76, 77) or not field(line, 103, 107):
                continue  # removed objects have no J2000 place or V
            vmag = float(field(line, 103, 107))
            if vmag > MAG_LIMIT:
                continue
            ra = 15.0 * (int(field(line, 76, 77)) + int(field(line, 78, 79)) / 60.0
                         + float(field(line, 80, 83)) / 3600.0)
            dec = (int(field(line, 85, 86)) + int(field(line, 87, 88)) / 60.0
                   + int(field(line, 89, 90)) / 3600.0)
            if field(line, 84, 84) == "-":
                dec = -dec
            pm_ra = field(line, 149, 154)
            pm_dec = field(line, 155, 160)
            parallax = field(line, 162, 166)
            if field(line, 161, 161) == "D" or not parallax or float(parallax) <= 0:
                parallax = ""  # trigonometric and positive only
            else:
                parallax = f"{float(parallax) * 1000:.0f}"
            velocity = field(line, 167, 170)
            yield "\t".join([
                str(number),
                names.get(number, ""),
                f"{ra:.6f}",
                f"{dec:.6f}",
                f"{float(pm_ra) * 1000:.0f}" if pm_ra else "0",
                f"{float(pm_dec) * 1000:.0f}" if pm_dec else "0",
                parallax,
                str(int(velocity)) if velocity else "",
                f"{vmag:.2f}",
            ])


def main():
    catalog, csn, fetched, out = sys.argv[1:5]
    names = iau_names(csn)
    lines = list(rows(catalog, names))
    header = [
        "# catalogue: bsc5",
        "# title: Yale Bright Star Catalogue, 5th revised edition (Hoffleit and Warren 1991), VizieR V/50",
        f"# version: V/50 catalog fetched {fetched}; IAU-CSN of 2022-04-04",
        "# epoch: 2000.0",
        "# frame: FK5 J2000",
        f"# selection: visual magnitude {MAG_LIMIT:.2f} or brighter; {len(lines)} stars",
        "# names: IAU Catalog of Star Names (WGSN), CC BY, matched by HR number",
        "# parallax: trigonometric only; a dynamical parallax is left empty",
        "# source: https://vizier.cfa.harvard.edu/ftp/cats/V/50/ and https://www.iau.org/public/themes/naming_stars/",
        COLUMNS,
    ]
    with open(out, "w", encoding="utf-8", newline="\n") as text:
        text.write("\n".join(header + lines) + "\n")
    named = sum(1 for line in lines if line.split("\t")[1])
    print(f"{len(lines)} stars, {named} named, {sum(len(l) + 1 for l in header + lines)} bytes")


main()
