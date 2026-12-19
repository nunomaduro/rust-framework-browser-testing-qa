<script setup>
import { Link, usePage } from '@inertiajs/vue3';
import { onMounted, ref } from 'vue';

const page = usePage();
// Lives as long as the layout does, which is across visits when pages keep it.
const scratch = ref('');

onMounted(() => {
    window.layoutMounts = (window.layoutMounts ?? 0) + 1;
});
</script>

<template>
    <nav>
        <Link href="/">Entries</Link>
        <Link href="/entries/create">New entry</Link>
        <Link href="/settings">Settings</Link>
        <Link href="/live">Live</Link>
    </nav>
    <p v-if="page.flash?.toast" id="toast" role="status">{{ page.flash.toast }}</p>
    <div class="frame">
        <aside id="sidebar" scroll-region>
            <label for="scratch">Scratchpad</label>
            <textarea id="scratch" v-model="scratch"></textarea>
            <p id="scratch-length">{{ scratch.length }} characters</p>
            <h2>Bookmarks</h2>
            <ul>
                <li v-for="n in 40" :key="n"><Link :href="`/entries/${n}`">Bookmark {{ n }}</Link></li>
            </ul>
        </aside>
        <main>
            <slot />
        </main>
    </div>
</template>

<style>
body { font-family: sans-serif; margin: 0; }
nav { display: flex; gap: 1rem; padding: .5rem 1rem; }
.frame { display: flex; gap: 1rem; padding: 0 1rem; }
#sidebar { width: 12rem; height: 18rem; overflow: auto; flex: none; }
#sidebar li { padding: .4rem 0; }
main { flex: 1; }
#entries li { min-height: 12rem; }
.error { color: #b00; }
</style>
