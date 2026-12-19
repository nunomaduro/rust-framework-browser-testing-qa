<script setup>
import { Head, Link, router, WhenVisible } from '@inertiajs/vue3';
import { ref } from 'vue';
import Layout from '../../Layout.vue';

defineOptions({ layout: Layout });

const props = defineProps({ entries: Array, page: Number, has_more: Boolean, total: Number, starred: Array, stats: Object });
const loading = ref(false);

// The server merges the next page's entries into the ones already shown, and the URL names the
// page, so the history entry holds every entry shown...
const more = () =>
    router.reload({
        only: ['entries', 'page', 'has_more'],
        data: { page: props.page + 1 },
        onStart: () => (loading.value = true),
        onFinish: () => (loading.value = false),
    });
</script>

<template>
    <Head title="Entries" />
    <h1>Entries</h1>
    <p id="total">{{ total }} entries, {{ entries.length }} shown</p>
    <ol id="entries">
        <li v-for="entry in entries" :key="entry.id" :id="`entry-${entry.id}`">
            <Link :href="`/entries/${entry.id}`">{{ entry.title }}</Link>
            <Link
                :href="`/entries/${entry.id}/star`"
                method="post"
                as="button"
                preserve-scroll
                :only="['starred']"
                class="star"
                :aria-pressed="String(starred.includes(entry.id))"
                :aria-label="`Star ${entry.title}`"
                >{{ starred.includes(entry.id) ? '★' : '☆' }}</Link
            >
        </li>
    </ol>
    <button v-if="has_more" id="more" type="button" :disabled="loading" @click="more">{{ loading ? 'Loading…' : 'Load more' }}</button>
    <WhenVisible data="stats">
        <template #fallback><p id="stats-loading">Loading stats…</p></template>
        <p id="stats">{{ stats.starred }} starred of {{ stats.total }}</p>
    </WhenVisible>
</template>
