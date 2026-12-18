<?php

namespace Tests\Browser;

use Tests\DuskTestCase;

class Batch08Test extends DuskTestCase
{
    use Scenarios;

    public function test_overhead_08a(): void { $this->overhead(); }
    public function test_overhead_08b(): void { $this->overhead(); }
    public function test_form_08(): void { $this->form(); }
    public function test_navigation_08(): void { $this->navigation(); }
    public function test_delayed_08(): void { $this->delayed(); }
    public function test_isolation_08(): void { $this->isolation(); }
}
