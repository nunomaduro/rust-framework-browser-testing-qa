<?php

namespace Tests\Browser;

use Laravel\Dusk\Browser;

/**
 * The five benchmark scenarios, as ../php-app/tests/Pest.php and ../rust-app/tests/browser.rs
 * write them. Dusk's assertions don't wait, so the delayed scenario uses `waitForTextIn`, and
 * Dusk has no console assertions, so isolation reads ChromeDriver's browser log.
 */
trait Scenarios
{
    /** A visit plus one assertion: the cost of a test. */
    protected function overhead(): void
    {
        $this->browse(fn (Browser $browser) => $browser->visit('/')->assertSee('Welcome'));
    }

    /** Fill every kind of field, submit, and check what the server received. */
    protected function form(): void
    {
        $this->browse(fn (Browser $browser) => $browser->visit('/form')
            ->type('name', 'Taylor Otwell')
            ->select('color', 'blue')
            ->check('terms')
            ->type('bio', 'Builds Laravel')
            ->press('Send')
            ->assertPathIs('/form')
            ->assertSeeIn('#name', 'Name: Taylor Otwell')
            ->assertSeeIn('#color', 'Color: blue')
            ->assertSeeIn('#terms', 'Terms: accepted')
            ->assertSeeIn('#bio', 'Bio: Builds Laravel'));
    }

    /** Click links, then go back, forward, and refresh. */
    protected function navigation(): void
    {
        $this->browse(function (Browser $browser) {
            $browser->visit('/nav/1')
                ->clickLink('Next')
                ->assertPathIs('/nav/2')
                ->clickLink('Next')
                ->assertPathIs('/nav/3')
                ->assertSee('Page 3')
                ->back()
                ->assertPathIs('/nav/2')
                ->assertSee('Page 2')
                ->forward()
                ->assertPathIs('/nav/3');

            $browser->script('window.marker = 1');

            $browser->refresh()
                ->assertPathIs('/nav/3')
                ->assertSee('Page 3')
                ->assertScript('typeof window.marker', 'undefined');
        });
    }

    /** Content a script adds after 300 ms: how quickly an assertion retries. */
    protected function delayed(): void
    {
        $this->browse(fn (Browser $browser) => $browser->visit('/delayed')->waitForTextIn('#target', 'Loaded late'));
    }

    /** Start with no cookies, console messages or JavaScript errors, then leave all three behind. */
    protected function isolation(): void
    {
        $this->browse(function (Browser $browser) {
            $browser->visit('/clean')
                ->assertSee('Leftover cookie: none')
                ->assertScript("document.cookie.includes('leftover')", false);
            $this->assertSame([], $browser->driver->manage()->getLog('browser'));

            $browser->visit('/dirty')
                ->assertSee('Dirty')
                ->assertScript("document.cookie.includes('leftover')", true);
        });
    }
}
