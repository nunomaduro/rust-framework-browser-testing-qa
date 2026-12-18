<?php

namespace Tests\Browser;

use Tests\DuskTestCase;

class Batch09Test extends DuskTestCase
{
    use Scenarios;

    public function test_overhead_09a(): void { $this->overhead(); }
    public function test_overhead_09b(): void { $this->overhead(); }
    public function test_form_09(): void { $this->form(); }
    public function test_navigation_09(): void { $this->navigation(); }
    public function test_delayed_09(): void { $this->delayed(); }
    public function test_isolation_09(): void { $this->isolation(); }
}
