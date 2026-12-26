#!/usr/bin/env bash
# Installs what bench.sh and scale.sh need: PHP 8.4 and Composer on Debian or Ubuntu (run.sh installs
# them on macOS), the Pest and Dusk apps' packages, Playwright's Chromium, ChromeDriver and
# Chrome headless shell. Then builds the Rust app's tests.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"

if [[ "$(uname)" == Linux ]]; then sudo apt-get update -q; fi
command -v php >/dev/null || sudo apt-get install -y -q php8.4-cli php8.4-xml php8.4-mbstring \
    php8.4-curl php8.4-sqlite3 php8.4-zip php8.4-intl php8.4-bcmath unzip composer bc jq

# The browser that Rust and Dusk drive. The second install only adds the system libraries that Chrome
# needs, which takes root.
install_shell=(npx --yes @puppeteer/browsers@3.3.3 install chrome-headless-shell@159.0.8154.112 --path ~/.laravel/browsers)
"${install_shell[@]}"
if [[ "$(uname)" == Linux ]]; then sudo env "PATH=$PATH" "${install_shell[@]}" --install-deps; fi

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

# The Rust app's tests, at the framework commit that its Cargo.toml pins.
cd "$here/rust-app"
cargo test -q --test browser --no-run
