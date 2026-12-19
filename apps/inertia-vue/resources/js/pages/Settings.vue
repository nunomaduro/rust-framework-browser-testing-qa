<script setup>
import { Head, useForm } from '@inertiajs/vue3';
import Layout from '../Layout.vue';

defineOptions({ layout: Layout });

const props = defineProps({ settings: Object });
const form = useForm({ ...props.settings });

const save = () =>
    form.put('/settings', {
        preserveScroll: true,
        onSuccess: () => form.defaults(),
    });
</script>

<template>
    <Head title="Settings" />
    <h1>Settings</h1>
    <p id="saved">Saved as {{ settings.name }}, {{ settings.theme }}, {{ settings.font_size }}px, {{ settings.digest }}, {{ settings.topics.join(' and ') || 'no topics' }}, newsletter {{ settings.newsletter ? 'on' : 'off' }}</p>
    <form @submit.prevent="save" novalidate>
        <label for="name">Display name</label>
        <input id="name" v-model.trim="form.name" />
        <p id="name-preview">[{{ form.name }}]</p>
        <p v-if="form.errors.name" id="name-error" class="error">{{ form.errors.name }}</p>

        <fieldset>
            <legend>Theme</legend>
            <label><input type="radio" name="theme" value="light" v-model="form.theme" /> Light</label>
            <label><input type="radio" name="theme" value="dark" v-model="form.theme" /> Dark</label>
            <label><input type="radio" name="theme" value="sepia" v-model="form.theme" /> Sepia</label>
        </fieldset>

        <label for="font_size">Font size</label>
        <input id="font_size" type="range" min="12" max="24" v-model.number="form.font_size" />
        <output id="font-size-value">{{ form.font_size }}px</output>

        <label for="digest">Digest</label>
        <select id="digest" v-model="form.digest">
            <option value="daily">Daily</option>
            <option value="weekly">Weekly</option>
            <option value="never">Never</option>
        </select>

        <fieldset>
            <legend>Topics</legend>
            <label><input type="checkbox" name="topics" value="birds" v-model="form.topics" /> Birds</label>
            <label><input type="checkbox" name="topics" value="plants" v-model="form.topics" /> Plants</label>
            <label><input type="checkbox" name="topics" value="weather" v-model="form.topics" /> Weather</label>
        </fieldset>
        <p v-if="form.errors.topics" id="topics-error" class="error">{{ form.errors.topics }}</p>

        <label><input type="checkbox" id="newsletter" name="newsletter" v-model="form.newsletter" /> Send me the newsletter</label>

        <label for="bio">Bio</label>
        <textarea id="bio" v-model.lazy="form.bio"></textarea>
        <p id="bio-preview">{{ form.bio }}</p>

        <p v-if="form.isDirty" id="dirty">Unsaved changes</p>
        <button type="submit" id="save-settings" :disabled="form.processing">Save settings</button>
    </form>
</template>
