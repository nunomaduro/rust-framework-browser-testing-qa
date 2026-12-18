<?php

namespace Tests\Browser;

use Tests\DuskTestCase;

class Batch06Test extends DuskTestCase
{
    use Scenarios;

    public function test_overhead_06a(): void { $this->overhead(); }
    public function test_overhead_06b(): void { $this->overhead(); }
    public function test_form_06(): void { $this->form(); }
    public function test_navigation_06(): void { $this->navigation(); }
    public function test_delayed_06(): void { $this->delayed(); }
    public function test_isolation_06(): void { $this->isolation(); }
}
