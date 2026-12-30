#!/bin/sh
set -e
cd "$(dirname "$0")/bench"
mkdir -p lib
maven=https://repo1.maven.org/maven2
for name in lib-scrambles lib-svglite scrambler-min2phase scrambler-threephase scrambler-sq12phase scrambler-fto3phase; do
    jar=$name-0.20.2.jar
    [ -f "lib/$jar" ] || curl -sSfL --retry 5 -o "lib/$jar" "$maven/org/worldcubeassociation/tnoodle/$name/0.20.2/$jar"
done
[ -f lib/gwtexporter-2.5.1.jar ] || curl -sSfL --retry 5 -o lib/gwtexporter-2.5.1.jar "$maven/org/timepedia/exporter/gwtexporter/2.5.1/gwtexporter-2.5.1.jar"
[ -f lib/slf4j-api-2.0.20.jar ] || curl -sSfL --retry 5 -o lib/slf4j-api-2.0.20.jar "$maven/org/slf4j/slf4j-api/2.0.20/slf4j-api-2.0.20.jar"
