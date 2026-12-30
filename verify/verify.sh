#!/bin/sh
set -e
cd "$(dirname "$0")/.."
unset JAVA_TOOL_OPTIONS _JAVA_OPTIONS
./fetch-tnoodle.sh
made=$(mktemp -d)
trap 'rm -r "$made"' EXIT
cargo build --release --locked --target-dir target
javac -d "$made" -cp "bench/lib/*" verify/Judge.java
for event in ${*:-333 222 444 555 666 777 333bf 333oh clock minx pyram skewb sq1 444bf 555bf fto}; do
    target/release/cubesheet-scrambler "$event" 200 --lines > "$made/$event"
    java -cp "bench/lib/*:$made" Judge "$event" "$made/$event" 2> /dev/null || { java -cp "bench/lib/*:$made" Judge "$event" "$made/$event"; exit 1; }
done
