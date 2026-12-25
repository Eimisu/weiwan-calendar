"""Derive a 4 KB festival table from the Hong Kong Observatory calendars.

Run with /usr/bin/python3 tools/update-traditional-dates.py. Cached source files
stay in .local/holiday-sources. Only ordinal dates are shipped with the app.
Each year contains ten little-endian u16 ordinals in NAMES order. A zero
means that festival has no occurrence in that Gregorian year (e.g. Laba).
"""
from concurrent.futures import ThreadPoolExecutor
from datetime import date, timedelta
from pathlib import Path
import re
import struct
import time
import urllib.request

ROOT = Path(__file__).resolve().parents[1]
CACHE = ROOT / '.local/holiday-sources'
NAMES = ('腊八', '除夕', '春节', '元宵', '清明', '端午', '七夕', '中秋', '重阳', '腊八')
MONTHS = {'正月': 1, '二月': 2, '三月': 3, '四月': 4, '五月': 5,
          '六月': 6, '七月': 7, '八月': 8, '九月': 9, '十月': 10,
          '十一月': 11, '十二月': 12}
TARGETS = {(12, '初八'): 0, (1, '十五'): 3, (5, '初五'): 5,
           (7, '初七'): 6, (8, '十五'): 7, (9, '初九'): 8}
ROW = re.compile(r'^(\d{4})年(\d{1,2})月(\d{1,2})日\s+(\S+)\s+星期\S+(.*)$')


def fetch(year):
    path = CACHE / f'T{year}c.txt'
    for attempt in range(4):
        try:
            if not path.exists():
                url = f'https://www.hko.gov.hk/tc/gts/time/calendar/text/files/T{year}c.txt'
                data = urllib.request.urlopen(url, timeout=40).read()
                # Cache only complete, parseable calendar files.
                text = data.decode('utf-8-sig')
                rows = [ROW.match(line) for line in text.splitlines()]
                assert sum(row is not None for row in rows) == (date(year, 12, 31) - date(year, 1, 1)).days + 1
                path.write_bytes(data)
            return year, path.read_text(encoding='utf-8-sig')
        except Exception:
            if attempt == 3:
                raise
            time.sleep(attempt + 1)


def main():
    CACHE.mkdir(parents=True, exist_ok=True)
    with ThreadPoolExecutor(max_workers=6) as pool:
        sources = dict(pool.map(fetch, range(1901, 2101)))
    # Start with lunar month 11 on 1901-01-01, per the Observatory's table.
    month, leap = 11, False
    records = {}
    for year in range(1901, 2101):
        values = [0] * len(NAMES)
        for line in sources[year].splitlines():
            match = ROW.match(line)
            if not match:
                continue
            y, m, d, lunar, terms = match.groups()
            day = date(int(y), int(m), int(d))
            ordinal = day.timetuple().tm_yday
            if lunar.endswith('月'):
                leap = lunar.startswith('閏')
                month = MONTHS[lunar.removeprefix('閏')]
                if month == 1 and not leap:
                    values[2] = ordinal
                    values[1] = ordinal - 1
            index = TARGETS.get((month, lunar))
            if index is not None and not leap:
                # A Gregorian year can contain two Laba dates. Slot 9 keeps
                # the second occurrence, e.g. January and December in 2022.
                if values[index]:
                    assert index == 0 and values[9] == 0, (year, index)
                    values[9] = ordinal
                else:
                    values[index] = ordinal
            if '清明' in terms:
                values[4] = ordinal
        assert all(values[i] for i in range(1, 9)), (year, values)
        records[year] = values
    data = b''.join(struct.pack('<10H', *records[year]) for year in range(1901, 2101))
    destination = ROOT / 'data/traditional-dates.bin'
    destination.parent.mkdir(exist_ok=True)
    destination.write_bytes(data)
    print(f'{destination}: {len(data)} bytes, 1901–2100')
    for year in (2025, 2026, 2027):
        print(year, list(zip(NAMES, [str(date(year, 1, 1) + timedelta(days=n-1)) if n else '—' for n in records[year]])))


if __name__ == '__main__':
    main()
