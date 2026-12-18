<?php

use Illuminate\Http\Request;
use Illuminate\Support\Facades\Route;

// The same pages as ../rust-app/src/lib.rs, byte for byte where possible.

Route::get('/', fn () => '<!doctype html><title>Home</title><h1>Welcome</h1><p>Benchmark home</p>');

Route::get('/form', fn () => '<!doctype html><title>Form</title>
<form method="post" action="/form">
<input type="hidden" name="_token" value="'.csrf_token().'">
<label>Name <input type="text" name="name"></label>
<label>Color <select name="color"><option value="red">Red</option><option value="green">Green</option><option value="blue">Blue</option></select></label>
<label><input type="checkbox" name="terms" value="yes"> Terms</label>
<label>Bio <textarea name="bio"></textarea></label>
<button type="submit">Send</button>
</form>');

Route::post('/form', fn (Request $request) => '<!doctype html><title>Received</title>
<p id="name">Name: '.e($request->input('name')).'</p>
<p id="color">Color: '.e($request->input('color')).'</p>
<p id="terms">Terms: '.($request->input('terms') === 'yes' ? 'accepted' : 'declined').'</p>
<p id="bio">Bio: '.e($request->input('bio')).'</p>');

Route::get('/nav/{n}', fn (int $n) => '<!doctype html><title>Page '.$n.'</title>
<h1>Page '.$n.'</h1><a href="/nav/'.($n + 1).'">Next</a>');

Route::get('/delayed', fn () => '<!doctype html><title>Delayed</title>
<div id="target">Waiting</div>
<script>setTimeout(() => { document.getElementById("target").textContent = "Loaded late"; }, 300);</script>');

Route::get('/clean', fn (Request $request) => '<!doctype html><title>Clean</title>
<p id="server">Leftover cookie: '.($request->cookie('leftover') !== null ? 'yes' : 'none').'</p>');

Route::get('/dirty', fn () => '<!doctype html><title>Dirty</title>
<p>Dirty</p>
<script>document.cookie = "leftover=1; path=/"; console.log("left behind"); throw new Error("left behind");</script>');
