<?php

namespace Tests\Browser;

use Tests\DuskTestCase;

class Batch04Test extends DuskTestCase
{
    use Scenarios;

    public function test_overhead_04a(): void { $this->overhead(); }
    public function test_overhead_04b(): void { $this->overhead(); }
    public function test_form_04(): void { $this->form(); }
    public function test_navigation_04(): void { $this->navigation(); }
    public function test_delayed_04(): void { $this->delayed(); }
    public function test_isolation_04(): void { $this->isolation(); }
}
