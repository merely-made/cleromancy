# Place index data

`places.bin` is built from three GeoNames dump files by
`src/bin/build_place_index.rs`:

- `cities5000.zip` (populated places of 5,000 people or more; 70,204 rows),
- `admin1CodesASCII.txt` (first-level division names),
- `countryInfo.txt` (country names),

all from <https://download.geonames.org/export/dump/>, fetched 2026-12-09
(`cities5000.zip` last modified 2026-12-09 02:46 UTC).

GeoNames data is licensed under the Creative Commons Attribution 4.0 License,
<https://creativecommons.org/licenses/by/4.0/>, and provided "as is" without
warranty of accuracy, timeliness or completeness. Attribution: GeoNames,
<https://www.geonames.org/>.

The index keeps each place's GeoNames id, name, ASCII name, division,
country, coordinates, population and time zone, and the folded name, ASCII
name, alternate names and the words inside the name and ASCII name as search
keys. It changes the source by folding the keys (compatibility
decomposition, marks dropped, lower case) and by leaving out every other
column.

To rebuild after a new dump:

```text
cargo run --release --bin build_place_index -- \
    cities5000.txt admin1CodesASCII.txt countryInfo.txt <dump date> data/places.bin
```
