<script setup>
import { Head, useForm } from '@inertiajs/vue3';
import Layout from '../../Layout.vue';

defineOptions({ layout: Layout });

// Remembered in the history entry, so going back to the page brings the draft back...
const form = useForm('NewEntry', { title: '', body: '', mood: 'calm', tags: [], rating: 3, attachment: null });

const submit = () => form.post('/entries', { forceFormData: true });
const discard = () => {
    form.reset();
    form.clearErrors();
};
</script>

<template>
    <Head title="New entry" />
    <h1>New entry</h1>
    <form @submit.prevent="submit" novalidate>
        <label for="title">Title</label>
        <input id="title" v-model="form.title" @input="form.clearErrors('title')" />
        <p v-if="form.errors.title" id="title-error" class="error">{{ form.errors.title }}</p>

        <label for="body">Notes</label>
        <textarea id="body" v-model="form.body"></textarea>
        <p v-if="form.errors.body" id="body-error" class="error">{{ form.errors.body }}</p>

        <label for="mood">Mood</label>
        <select id="mood" v-model="form.mood">
            <option value="calm">Calm</option>
            <option value="happy">Happy</option>
            <option value="tired">Tired</option>
            <option value="curious">Curious</option>
            <option value="grumpy">Grumpy</option>
        </select>
        <p v-if="form.errors.mood" id="mood-error" class="error">{{ form.errors.mood }}</p>

        <fieldset>
            <legend>Tags</legend>
            <label><input type="checkbox" name="tags" value="morning" v-model="form.tags" /> Morning</label>
            <label><input type="checkbox" name="tags" value="outdoors" v-model="form.tags" /> Outdoors</label>
            <label><input type="checkbox" name="tags" value="people" v-model="form.tags" /> People</label>
        </fieldset>
        <p id="tag-count">{{ form.tags.length }} tags</p>

        <label for="rating">Rating</label>
        <input id="rating" type="number" v-model.number="form.rating" />
        <p id="rating-type">{{ typeof form.rating }}</p>
        <p v-if="form.errors.rating" id="rating-error" class="error">{{ form.errors.rating }}</p>

        <label for="attachment">Attachment</label>
        <input id="attachment" type="file" @input="form.attachment = $event.target.files[0]" />
        <p v-if="form.errors.attachment" id="attachment-error" class="error">{{ form.errors.attachment }}</p>
        <progress v-if="form.progress" id="progress" :value="form.progress.percentage" max="100">{{ form.progress.percentage }}%</progress>

        <p v-if="form.isDirty" id="dirty">Unsaved changes</p>
        <button type="submit" id="save" :disabled="form.processing">{{ form.processing ? 'Saving…' : 'Save entry' }}</button>
        <button type="button" id="discard" @click="discard">Discard draft</button>
    </form>
</template>
