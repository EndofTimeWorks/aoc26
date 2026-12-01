#!/bin/bash
# tools/fetch_day.sh [day]
# waits for unlock (midnight ET), scaffolds the day, grabs input + puzzle text
# no day = whichever one unlocks in the next 10 min. AOC_SESSION is read through fish
YEAR=2026
cd "$(dirname "$0")/.." || exit 1
day=${1:-$(TZ=America/New_York date -d '+10 min' +%-d)}
nn=$(printf '%02d' "$day")
target=$(TZ=America/New_York date -d "$YEAR-12-$nn 00:00:00" +%s)
now=$(date +%s)
[ "$target" -gt "$now" ] && sleep $((target - now))
echo "day $day: unlocked, $(date +%T)"
for i in $(seq 1 30); do
  fish -c "python3 src/_gen.py $day" 2>&1
  [ -s "src/data/input_$nn.txt" ] && break
  sleep 2
done
[ -s "src/data/input_$nn.txt" ] || { echo "day $day: FAILED, input still empty (bad cookie? or no such day)"; exit 2; }
# needs the cookie or part 2 never shows up
session=$(fish -c 'echo $AOC_SESSION')
curl -s "https://adventofcode.com/$YEAR/day/$day" -H 'User-Agent: aoc26 input fetcher' -H "Cookie: session=$session" \
  | python3 -I -c '
import sys,re,html
t=sys.stdin.read()
arts=re.findall(r"<article.*?</article>",t,re.S)
out="\n\n".join(re.sub(r"<[^>]+>","",re.sub(r"</?(p|li|pre|h2)[^>]*>","\n",a)) for a in arts)
print(html.unescape(out))' > "src/data/puzzle_$nn.txt"
echo "day $day: done $(date +%T), $(wc -l < src/data/input_$nn.txt) input lines"
