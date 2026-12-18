#!/usr/bin/env bash
# Writes N tests, N/6 batch files, to the Pest and Dusk apps: ./batches.sh 120. bench.sh needs 60.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
batches=$(( ${1:?number of tests} / 6 ))
rm -f "$here"/php-app/tests/Browser/Batch*Test.php "$here"/dusk-app/tests/Browser/Batch*Test.php
for i in $(seq -w 1 "$batches" | sed 's/^\(.\)$/0\1/'); do
    cat > "$here/php-app/tests/Browser/Batch${i}Test.php" <<PHP
<?php

test('overhead ${i}a', fn () => overhead());
test('overhead ${i}b', fn () => overhead());
test('form ${i}', fn () => form());
test('navigation ${i}', fn () => navigation());
test('delayed ${i}', fn () => delayed());
test('isolation ${i}', fn () => isolation());
PHP
    cat > "$here/dusk-app/tests/Browser/Batch${i}Test.php" <<PHP
<?php

namespace Tests\Browser;

use Tests\DuskTestCase;

class Batch${i}Test extends DuskTestCase
{
    use Scenarios;

    public function test_overhead_${i}a(): void { \$this->overhead(); }
    public function test_overhead_${i}b(): void { \$this->overhead(); }
    public function test_form_${i}(): void { \$this->form(); }
    public function test_navigation_${i}(): void { \$this->navigation(); }
    public function test_delayed_${i}(): void { \$this->delayed(); }
    public function test_isolation_${i}(): void { \$this->isolation(); }
}
PHP
done
