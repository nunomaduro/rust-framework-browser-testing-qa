<?php

namespace Tests\Browser;

use Tests\DuskTestCase;

class Batch05Test extends DuskTestCase
{
    use Scenarios;

    public function test_overhead_05a(): void { $this->overhead(); }
    public function test_overhead_05b(): void { $this->overhead(); }
    public function test_form_05(): void { $this->form(); }
    public function test_navigation_05(): void { $this->navigation(); }
    public function test_delayed_05(): void { $this->delayed(); }
    public function test_isolation_05(): void { $this->isolation(); }
}
