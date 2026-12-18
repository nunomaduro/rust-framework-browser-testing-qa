<?php

namespace Tests\Browser;

use Tests\DuskTestCase;

class Batch02Test extends DuskTestCase
{
    use Scenarios;

    public function test_overhead_02a(): void { $this->overhead(); }
    public function test_overhead_02b(): void { $this->overhead(); }
    public function test_form_02(): void { $this->form(); }
    public function test_navigation_02(): void { $this->navigation(); }
    public function test_delayed_02(): void { $this->delayed(); }
    public function test_isolation_02(): void { $this->isolation(); }
}
