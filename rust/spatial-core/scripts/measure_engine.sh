#!/bin/sh
# Lesson 007c: one measurement sweep (007a contract v1, ADR 0004).
#
# usage (from the repository root):
#   rust/spatial-core/scripts/measure_engine.sh <v1-fixture> <v2-fixture>
#
# Fixture paths must be repository-relative (no private absolute paths in the
# manifest). Builds the release runner (outside any timing), creates a new run
# directory data/final/engine_measurements/<run-id>/ that is never reused, runs
# 8 cases x 2 modes as 16 processes under /usr/bin/time -l with alternating mode
# order, and writes manifest.txt, observations.csv, processes.csv and raw/ logs.
# macOS only. Stops after 600 s or on a failed correctness check.
set -eu

[ "$(uname -s)" = Darwin ] || { echo "macOS only (ADR 0004)" >&2; exit 2; }
[ $# -eq 2 ] || { echo "usage: $0 <v1-fixture> <v2-fixture>" >&2; exit 2; }
repo=$(git rev-parse --show-toplevel)
cd "$repo"
for fixture in "$1" "$2"; do
    case "$fixture" in
        /*) echo "fixture paths must be repository-relative: $fixture" >&2; exit 2 ;;
    esac
    [ -f "$fixture" ] || { echo "missing fixture: $fixture" >&2; exit 2; }
done

manifest_path=rust/spatial-core/Cargo.toml
cargo build --manifest-path "$manifest_path" --release --example engine_measurements \
    --locked --offline --jobs 2
runner=rust/spatial-core/target/release/examples/engine_measurements
[ -x "$runner" ] || { echo "release runner not found at $runner" >&2; exit 2; }

schema=2   # must match SCHEMA_VERSION in examples/engine_measurements.rs
run_id=$(date -u +%Y%m%dT%H%M%SZ)
root=data/final/engine_measurements
mkdir -p "$root"
dir="$root/$run_id"
mkdir "$dir"            # fails if the run already exists: never overwrite
mkdir "$dir/raw"

dirty=false
[ -z "$(git status --porcelain)" ] || dirty=true
{
    echo "schema_version=$schema"
    echo "run_id=$run_id"
    echo "git_revision=$(git rev-parse HEAD)"
    echo "git_dirty=$dirty"
    echo "cargo=$(cargo --version)"
    echo "rustc=$(rustc --version)"
    echo "profile=release"
    echo "host=$(cargo -vV | sed -n 's/^host: //p')"
    echo "os=macOS $(sw_vers -productVersion) $(uname -m)"
    echo "cpu=$(sysctl -n machdep.cpu.brand_string)"
    echo "cache=uncontrolled-warm"
    echo "order=one process per (source, case, mode); modes alternate, first mode flips per case"
    echo "repetitions=1 warm-up + 5 measured per process; fresh table and SessionContext per observation"
    echo "timer=std::time::Instant, nanoseconds; empty CSV field = unavailable"
    echo "disk_read=ri_diskio_bytesread, cumulative bytes read from storage by the process (schema 2)"
    for fixture in "$1" "$2"; do
        echo "fixture=$fixture bytes=$(stat -f %z "$fixture") sha256=$(shasum -a 256 "$fixture" | cut -d' ' -f1)"
        layout="$(dirname "$fixture")/layout.txt"
        [ ! -f "$layout" ] || echo "fixture_layout=$(head -n 1 "$layout")"
    done
    echo "runner=$runner <run-id> <source> <fixture> <case> <mode> <process> $dir/observations.csv"
} > "$dir/manifest.txt"

echo "schema_version,run_id,process,source,case,mode,exit_status,multiset,real_s,user_s,sys_s,max_rss_bytes,peak_footprint_bytes" \
    > "$dir/processes.csv"

started=$(date +%s)
process=0
index=0
status=0
for spec in \
    "copc-v1 $1 v1-q1" "copc-v1 $1 v1-control" "copc-v1 $1 v1-whole" \
    "copc-v2 $2 v2-small" "copc-v2 $2 v2-octant" "copc-v2 $2 v2-slab" \
    "copc-v2 $2 v2-whole" "copc-v2 $2 v2-class"
do
    set -- $spec
    source=$1 fixture=$2 case=$3
    if [ $((index % 2)) -eq 0 ]; then modes="full selective"; else modes="selective full"; fi
    index=$((index + 1))
    for mode in $modes; do
        if [ $(( $(date +%s) - started )) -gt 600 ]; then
            echo "stopped: sweep exceeded 600 s" | tee -a "$dir/manifest.txt" >&2
            exit 3
        fi
        out="$dir/raw/process-$process.stdout"
        time_log="$dir/raw/process-$process.time"
        exit_status=0
        /usr/bin/time -l "$runner" "$run_id" "$source" "$fixture" "$case" "$mode" \
            "$process" "$dir/observations.csv" > "$out" 2> "$time_log" || exit_status=$?
        multiset=$(sed -n 's/^multiset=//p' "$out")
        clause=$(sed -n 's/^clause=//p' "$out")
        grep -q "^case=$case " "$dir/manifest.txt" || echo "case=$case source=$source where=$clause" >> "$dir/manifest.txt"
        real=$(awk '/ real /{print $1}' "$time_log")
        user=$(awk '/ real /{print $3}' "$time_log")
        sys=$(awk '/ real /{print $5}' "$time_log")
        rss=$(awk '/maximum resident set size/{print $1}' "$time_log")
        footprint=$(awk '/peak memory footprint/{print $1}' "$time_log")
        echo "$schema,$run_id,$process,$source,$case,$mode,$exit_status,$multiset,$real,$user,$sys,$rss,$footprint" \
            >> "$dir/processes.csv"
        echo "process=$process $source $case $mode exit=$exit_status multiset=$multiset real_s=$real"
        if [ "$exit_status" -ne 0 ]; then status=$exit_status; fi
        process=$((process + 1))
    done
done

echo "elapsed_s=$(( $(date +%s) - started ))" >> "$dir/manifest.txt"
kib=$(du -sk "$dir" | cut -f1)
echo "run_dir_kib=$kib" >> "$dir/manifest.txt"
[ "$kib" -le 10240 ] || echo "warning: run directory exceeds 10 MiB" >&2
echo "run_dir=$dir"
exit "$status"
