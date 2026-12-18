<?php

namespace Tests\Browser;

use Tests\DuskTestCase;

class Batch10Test extends DuskTestCase
{
    use Scenarios;

    public function test_overhead_10a(): void { $this->overhead(); }
    public function test_overhead_10b(): void { $this->overhead(); }
    public function test_form_10(): void { $this->form(); }
    public function test_navigation_10(): void { $this->navigation(); }
    public function test_delayed_10(): void { $this->delayed(); }
    public function test_isolation_10(): void { $this->isolation(); }
}
