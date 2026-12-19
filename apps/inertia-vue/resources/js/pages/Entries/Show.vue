<script setup>
import { Head, Link } from '@inertiajs/vue3';
import Layout from '../../Layout.vue';

defineOptions({ layout: Layout });

defineProps({ entry: Object, previous: Number, next: Number });
</script>

<template>
    <Head :title="entry.title" />
    <h1>{{ entry.title }}</h1>
    <p id="body">{{ entry.body }}</p>
    <dl>
        <dt>Mood</dt><dd id="mood">{{ entry.mood }}</dd>
        <dt>Tags</dt><dd id="tags">{{ entry.tags.length ? entry.tags.join(', ') : 'none' }}</dd>
        <dt>Rating</dt><dd id="rating">{{ entry.rating }} of 5</dd>
        <dt>Attachment</dt>
        <dd id="attachment">{{ entry.attachment ? `${entry.attachment.name} (${entry.attachment.size} bytes)` : 'none' }}</dd>
    </dl>
    <p>
        <Link v-if="previous" :href="`/entries/${previous}`" id="previous">Previous entry</Link>
        <Link v-if="next" :href="`/entries/${next}`" id="next">Next entry</Link>
        <Link href="/" id="all">All entries</Link>
    </p>
</template>
