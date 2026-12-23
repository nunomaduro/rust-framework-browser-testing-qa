#!/usr/bin/env bash
# Installs what bench.sh and scale.sh need: PHP 8.4 and Composer on Debian or Ubuntu (run.sh installs
# them on macOS), the Pest and Dusk apps' packages, Playwright's Chromium, ChromeDriver, agent-browser
# and Chrome headless shell. Then makes and builds the two copies of the Rust app.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"

command -v php >/dev/null || sudo apt-get install -y -q php8.4-cli php8.4-xml php8.4-mbstring \
    php8.4-curl php8.4-sqlite3 php8.4-zip php8.4-intl php8.4-bcmath unzip composer bc jq

# The Rust app's browser tests, and its versions of agent-browser and the shell.
if [[ "$(agent-browser --version 2>/dev/null)" != "agent-browser 0.45.1" ]]; then
    if [[ -w "$(npm root -g)" ]]; then npm i -g agent-browser@0.45.1; else sudo npm i -g agent-browser@0.45.1; fi
fi
if [[ "$(uname)" == Linux ]]; then agent-browser install --with-deps; fi
npx --yes @puppeteer/browsers@3.3.3 install chrome-headless-shell@159.0.8154.112 --path ~/.agent-browser/browsers

for app in php-app dusk-app; do
    cd "$here/$app"
    [[ -f .env ]] || cp .env.example .env
    composer install --no-interaction -q
    grep -q '^APP_KEY=base64' .env || php artisan key:generate -q
done

# Pest drives Playwright, whose `run-server` must keep its stdin open: see bin/playwright.
cd "$here/php-app"
npm install --silent
npx playwright install --with-deps chromium
ln -sf ../../bin/playwright node_modules/.bin/playwright

# Dusk drives the app that `php artisan serve` serves on port 8000, with database sessions.
cd "$here/dusk-app"
perl -pi -e 's#^APP_URL=.*#APP_URL=http://127.0.0.1:8000#' .env
touch database/database.sqlite
php artisan migrate --force -q
php artisan dusk:chrome-driver 159 -q

# Two copies of the Rust app, which differ only in the framework's commit. The lockfile names it too.
pinned="$(perl -ne 'print $1 if /rev = "([0-9a-f]{40})"/' "$here/rust-app/Cargo.toml")"
copy_rust_app() {
    local app="$here/rust-app-$1" file
    mkdir -p "$app"
    rm -rf "$app/src" "$app/tests"
    cp -R "$here/rust-app/src" "$here/rust-app/tests" "$app/"
    for file in Cargo.toml Cargo.lock; do sed "s/$pinned/$2/g" "$here/rust-app/$file" > "$app/$file"; done
    (cd "$app" && cargo test -q --test browser --no-run)
}
copy_rust_app native 18bd65e46a86da8ee3cf0514960b94783f6492ea # browser-testing-native, which drives Chrome itself
copy_rust_app agent 105d370446ce3e944d3f6207b24b2f416eb5d5d7 # browser-testing, which runs agent-browser
