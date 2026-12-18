<?php

// The five benchmark scenarios. tests/Browser/BatchNNTest.php call them, as ../rust-app/tests/browser.rs does.
// The tests are split across ten files because Pest's --parallel hands whole files to its workers.

pest()->extend(Tests\TestCase::class)->in('Browser');

/** A visit plus one assertion: the cost of a test. */
function overhead(): void
{
    visit('/')->assertSee('Welcome');
}

/** Fill every kind of field, submit, and check what the server received. */
function form(): void
{
    visit('/form')
        ->fill('name', 'Taylor Otwell')
        ->select('color', 'blue')
        ->check('terms')
        ->fill('bio', 'Builds Laravel')
        ->press('Send')
        ->assertPathIs('/form')
        ->assertSeeIn('#name', 'Name: Taylor Otwell')
        ->assertSeeIn('#color', 'Color: blue')
        ->assertSeeIn('#terms', 'Terms: accepted')
        ->assertSeeIn('#bio', 'Bio: Builds Laravel');
}

/** Click links, then go back, forward, and refresh. */
function navigation(): void
{
    $page = visit('/nav/1')
        ->click('Next')
        ->assertPathIs('/nav/2')
        ->click('Next')
        ->assertPathIs('/nav/3')
        ->assertSee('Page 3')
        ->back()
        ->assertPathIs('/nav/2')
        ->assertSee('Page 2')
        ->forward()
        ->assertPathIs('/nav/3');

    $page->script('window.marker = 1');

    $page->refresh()
        ->assertPathIs('/nav/3')
        ->assertSee('Page 3')
        ->assertScript('typeof window.marker', 'undefined');
}

/** Content a script adds after 300 ms: how quickly an assertion retries. */
function delayed(): void
{
    visit('/delayed')->assertSeeIn('#target', 'Loaded late');
}

/** Start with no cookies, console messages or JavaScript errors, then leave all three behind. */
function isolation(): void
{
    $page = visit('/clean')
        ->assertSee('Leftover cookie: none')
        ->assertScript("document.cookie.includes('leftover')", false)
        ->assertNoConsoleLogs()
        ->assertNoJavaScriptErrors();

    $page->navigate('/dirty')
        ->assertSee('Dirty')
        ->assertScript("document.cookie.includes('leftover')", true);
}
