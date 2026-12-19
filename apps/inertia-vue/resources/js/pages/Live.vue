<script setup>
import { Head, usePoll } from '@inertiajs/vue3';
import { ref } from 'vue';
import Layout from '../Layout.vue';

defineOptions({ layout: Layout });

defineProps({ visitors: Number });
const polling = ref(true);
const { start, stop } = usePoll(300, { only: ['visitors'] });
const toggle = () => {
    polling.value ? stop() : start();
    polling.value = !polling.value;
};
</script>

<template>
    <Head title="Live" />
    <h1>Live</h1>
    <p id="visitors">{{ visitors }} visitors</p>
    <button type="button" id="toggle-polling" @click="toggle">{{ polling ? 'Pause updates' : 'Resume updates' }}</button>
</template>
