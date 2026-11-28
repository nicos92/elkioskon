<script setup lang="ts">
import { computed } from "vue";
import { RouterLink } from "vue-router";
import type { StatCardProps } from "./types/statCard.types";

const props = defineProps<StatCardProps>();

const linkAttrs = computed(() => (props.to ? { to: props.to } : {}));
</script>

<template>
    <component
        :is="props.to ? RouterLink : 'div'"
        v-bind="linkAttrs"
        class="stat-card"
        :class="{ 'stat-card--link': !!props.to }"
    >
        <div class="stat-icon" :class="props.tone ?? 'primary'">
            <svg
                v-if="props.icon === 'articulos'"
                xmlns="http://www.w3.org/2000/svg"
                width="24"
                height="24"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="2"
                stroke-linecap="round"
                stroke-linejoin="round"
            >
                <path
                    d="M21 16V8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16z"
                />
            </svg>
            <svg
                v-else-if="props.icon === 'usuarios'"
                xmlns="http://www.w3.org/2000/svg"
                width="24"
                height="24"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="2"
                stroke-linecap="round"
                stroke-linejoin="round"
            >
                <path d="M17 21v-2a4 4 0 0 0-4-4H5a4 4 0 0 0-4 4v2" />
                <circle cx="9" cy="7" r="4" />
                <path d="M23 21v-2a4 4 0 0 0-3-3.87" />
                <path d="M16 3.13a4 4 0 0 1 0 7.75" />
            </svg>
            <svg
                v-else-if="props.icon === 'proveedores'"
                xmlns="http://www.w3.org/2000/svg"
                width="24"
                height="24"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="2"
                stroke-linecap="round"
                stroke-linejoin="round"
            >
                <path d="M1 3h15v13H1z" />
                <path d="M16 8h4l3 3v5h-7V8z" />
                <circle cx="5.5" cy="18.5" r="2.5" />
                <circle cx="18.5" cy="18.5" r="2.5" />
            </svg>
            <svg
                v-else-if="props.icon === 'ventas'"
                xmlns="http://www.w3.org/2000/svg"
                width="24"
                height="24"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="2"
                stroke-linecap="round"
                stroke-linejoin="round"
            >
                <line x1="12" y1="1" x2="12" y2="23" />
                <path
                    d="M17 5H9.5a3.5 3.5 0 0 0 0 7h5a3.5 3.5 0 0 1 0 7H6"
                />
            </svg>
            <svg
                v-else-if="props.icon === 'categorias'"
                xmlns="http://www.w3.org/2000/svg"
                width="24"
                height="24"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="2"
                stroke-linecap="round"
                stroke-linejoin="round"
            >
                <path
                    d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"
                />
            </svg>
            <svg
                v-else-if="props.icon === 'subCategorias'"
                xmlns="http://www.w3.org/2000/svg"
                width="24"
                height="24"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="2"
                stroke-linecap="round"
                stroke-linejoin="round"
            >
                <path
                    d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"
                />
                <line x1="12" y1="11" x2="12" y2="17" />
                <line x1="9" y1="14" x2="15" y2="14" />
            </svg>
        </div>
        <div class="stat-info">
            <span class="stat-value">{{ props.value }}</span>
            <span class="stat-label">{{ props.label }}</span>
            <span v-if="props.sub" class="stat-sub">{{ props.sub }}</span>
        </div>
    </component>
</template>

<style scoped>
.stat-card {
    background: var(--color-surface);
    padding: 1.5rem;
    border-radius: 12px;
    box-shadow: 0 2px 8px rgba(var(--color-shadow-rgb), 0.1);
    display: flex;
    align-items: center;
    gap: 1rem;
    color: var(--color-text);
    box-sizing: border-box;
}

.stat-card--link {
    text-decoration: none;
    transition:
        transform 0.15s ease,
        box-shadow 0.15s ease;
}

.stat-card--link:hover {
    transform: translateY(-1px);
    box-shadow: 0 4px 12px rgba(var(--color-shadow-rgb), 0.18);
}

.stat-card--link:focus-visible {
    outline: 2px solid var(--color-primary);
    outline-offset: 2px;
}

.stat-icon {
    width: 48px;
    height: 48px;
    border-radius: 12px;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
}

.stat-icon.primary {
    background: color-mix(in srgb, var(--color-primary) 15%, var(--color-surface));
    color: var(--color-primary);
}

.stat-icon.success {
    background: color-mix(in srgb, var(--color-success) 15%, var(--color-surface));
    color: var(--color-success);
}

.stat-icon.warning {
    background: color-mix(in srgb, var(--color-warning) 15%, var(--color-surface));
    color: var(--color-warning);
}

.stat-icon.danger {
    background: color-mix(in srgb, var(--color-danger) 15%, var(--color-surface));
    color: var(--color-danger);
}

.stat-info {
    display: flex;
    flex-direction: column;
}

.stat-value {
    font-size: 1.75rem;
    font-weight: 700;
    color: var(--color-text);
}

.stat-label {
    font-size: 0.875rem;
    color: var(--color-text-muted);
}

.stat-sub {
    font-size: 0.75rem;
    color: var(--color-text-muted);
    margin-top: 0.25rem;
}
</style>
