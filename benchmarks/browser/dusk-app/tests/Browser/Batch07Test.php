<?php

namespace Tests\Browser;

use Tests\DuskTestCase;

class Batch07Test extends DuskTestCase
{
    use Scenarios;

    public function test_overhead_07a(): void { $this->overhead(); }
    public function test_overhead_07b(): void { $this->overhead(); }
    public function test_form_07(): void { $this->form(); }
    public function test_navigation_07(): void { $this->navigation(); }
    public function test_delayed_07(): void { $this->delayed(); }
    public function test_isolation_07(): void { $this->isolation(); }
}
