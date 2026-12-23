#!/usr/bin/env bash
# Installs what bench.sh and scale.sh need on Debian, Ubuntu or macOS (where PHP,
# Composer, bc and jq must already be installed): PHP 8.4, Composer, the Pest and Dusk
# apps' packages, Playwright's Chromium, ChromeDriver, agent-browser and Chrome headless shell, and
# builds the Rust app's tests.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"

command -v php >/dev/null || sudo apt-get install -y -q php8.4-cli php8.4-xml php8.4-mbstring \
    php8.4-curl php8.4-sqlite3 php8.4-zip php8.4-intl php8.4-bcmath unzip composer bc jq

# The Rust app's browser tests, and its versions of agent-browser and the shell.
command -v agent-browser >/dev/null || npm i -g agent-browser@0.45.1
# Linux needs the system libraries this installs. macOS needs none, and the tests don't use the full
# Chrome it downloads.
[[ "$(uname)" == Darwin ]] || agent-browser install --with-deps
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
sed -i.bak 's#^APP_URL=.*#APP_URL=http://127.0.0.1:8000#' .env && rm .env.bak
touch database/database.sqlite
php artisan migrate --force -q
php artisan dusk:chrome-driver 159 -q

cd "$here/rust-app"
cargo test -q --test browser --no-run
