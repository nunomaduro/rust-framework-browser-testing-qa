<?php

namespace Tests\Browser;

use Tests\DuskTestCase;

class Batch03Test extends DuskTestCase
{
    use Scenarios;

    public function test_overhead_03a(): void { $this->overhead(); }
    public function test_overhead_03b(): void { $this->overhead(); }
    public function test_form_03(): void { $this->form(); }
    public function test_navigation_03(): void { $this->navigation(); }
    public function test_delayed_03(): void { $this->delayed(); }
    public function test_isolation_03(): void { $this->isolation(); }
}
