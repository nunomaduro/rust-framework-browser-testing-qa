<?php

namespace Tests\Browser;

use Tests\DuskTestCase;

class Batch01Test extends DuskTestCase
{
    use Scenarios;

    public function test_overhead_01a(): void { $this->overhead(); }
    public function test_overhead_01b(): void { $this->overhead(); }
    public function test_form_01(): void { $this->form(); }
    public function test_navigation_01(): void { $this->navigation(); }
    public function test_delayed_01(): void { $this->delayed(); }
    public function test_isolation_01(): void { $this->isolation(); }
}
