#!/usr/bin/env bash
# Clones this repository, installs everything, and runs the benchmark on Linux or macOS:
#
#   curl -fsSL https://raw.githubusercontent.com/nunomaduro/rust-framework-browser-testing-qa/main/benchmarks/browser/run.sh | bash
#
# It clones into ./rust-framework-browser-testing-qa, or updates it. In a checkout, ./run.sh uses that
# checkout as it is. For fewer runs than 5, put RUNS=1 before `bash`.
set -euo pipefail

need() {
    command -v "$1" > /dev/null && return
    if [[ "$(uname)" == Darwin ]]; then brew install "$1"; else echo "Install $1 first." >&2; exit 1; fi
}

# A function, so bash has read the whole script before anything else can read its input.
main() {
    local directory name=rust-framework-browser-testing-qa bash=bash tool
    directory="$(cd "$(dirname "${BASH_SOURCE[0]:-.}")" && pwd)"
    if [[ ! -f "$directory/lib.sh" ]]; then
        if [[ -d "$name" ]]; then git -C "$name" pull --ff-only; else git clone "https://github.com/nunomaduro/$name"; fi
        directory="$PWD/$name/benchmarks/browser"
    fi

    if [[ "$(uname)" == Darwin ]]; then
        command -v brew > /dev/null || { echo "Install Homebrew first: https://brew.sh" >&2; exit 1; }
        # macOS has bash 3.2, and bench.sh needs 5.
        bash="$(brew --prefix)/bin/bash"
        [[ -x "$bash" ]] || brew install bash
        for tool in php composer jq; do need "$tool"; done
    fi
    need node
    if ! command -v cargo > /dev/null; then
        [[ -x "$HOME/.cargo/bin/cargo" ]] || curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
        export PATH="$HOME/.cargo/bin:$PATH"
    fi

    "$bash" "$directory/setup.sh"
    "$bash" "$directory/bench.sh"
    echo
    echo "Results: $directory/results/summary.md"
    echo "For 60, 120 and 300 tests: $bash $directory/scale.sh"
}

main < /dev/null
