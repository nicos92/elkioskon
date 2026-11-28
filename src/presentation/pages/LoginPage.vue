<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { useRouter, useRoute } from "vue-router";
import { useAuthStore, usePersonalizacionStore } from "../stores";
import { leerRutaRespaldoPrevio } from "../utils/restauracion";

const router = useRouter();
const route = useRoute();
const authStore = useAuthStore();
const personalizacionStore = usePersonalizacionStore();

const username = ref("");
const password = ref("");
const isLoading = ref(false);
const dbReady = ref(false);

const passwordChanged = computed(() => route.query.passwordChanged === "1");
const restaurado = computed(() => route.query.restaurado === "1");
// Se lee una sola vez al entrar: el login se puede recargar sin perder el aviso
// de que se restauró una copia, pero la ruta ya se mostró en el aviso anterior.
const respaldoPrevio = ref<string | null>(leerRutaRespaldoPrevio());

onMounted(async () => {
    try {
        await authStore.ensureDbReady();
    } finally {
        dbReady.value = true;
        await personalizacionStore.ensureLoaded();
    }
});

async function handleLogin() {
    if (!username.value || !password.value || !dbReady.value) return;

    isLoading.value = true;
    const success = await authStore.login(username.value, password.value);
    isLoading.value = false;

    if (success) {
        router.push({ name: "home" });
    }
}
</script>

<template>
    <div class="login-container">
        <div class="login-inner">
            <h1 v-if="!dbReady" class="app-name">
                {{ personalizacionStore.config.nombre }}
            </h1>

            <transition name="fade-slide">
                <div v-if="dbReady" class="login-card">
                    <img
                        v-if="personalizacionStore.logoDataUrl"
                        :src="personalizacionStore.logoDataUrl"
                        :alt="`Logo de ${personalizacionStore.config.nombre}`"
                        class="login-logo"
                    />
                    <h2>Iniciar Sesión</h2>

                    <div v-if="passwordChanged" class="success-message">
                        Contraseña cambiada correctamente. Vuelva a ingresar.
                    </div>

                    <div v-if="restaurado" class="success-message">
                        Copia de seguridad restaurada. Ingrese con las
                        credenciales que quedaron en la copia.
                        <template v-if="respaldoPrevio">
                            <br />
                            Sus datos anteriores quedaron en
                            <span class="ruta-previa">{{ respaldoPrevio }}</span
                            >.
                        </template>
                    </div>

                    <form @submit.prevent="handleLogin">
                        <div class="form-group">
                            <label for="username">Usuario</label>
                            <input
                                id="username"
                                v-model="username"
                                type="text"
                                placeholder="Ingrese su usuario"
                                :disabled="isLoading"
                                autofocus
                            />
                        </div>

                        <div class="form-group">
                            <label for="password">Contraseña</label>
                            <input
                                id="password"
                                v-model="password"
                                type="password"
                                placeholder="Ingrese su contraseña"
                                :disabled="isLoading"
                            />
                        </div>

                        <div v-if="authStore.error" class="error-message">
                            {{ authStore.error }}
                        </div>

                        <button
                            type="submit"
                            :disabled="isLoading || !username || !password"
                        >
                            {{ isLoading ? "Iniciando sesión..." : "Entrar" }}
                        </button>
                    </form>
                </div>
            </transition>
        </div>
    </div>
</template>

<style scoped>
.login-container {
    min-height: 100vh;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    background: var(--color-bg);
    position: relative;
    overflow: hidden;
}

.login-inner {
    position: relative;
    z-index: 1;
    width: 100%;
    max-width: 400px;
    display: flex;
    flex-direction: column;
    align-items: center;
}

.login-logo {
    display: block;
    max-width: 88px;
    max-height: 88px;
    object-fit: contain;
    margin: 0 auto 1rem;
}

.app-name {
    margin: 0;
    font-size: 2.75rem;
    font-weight: 700;
    text-align: center;
    color: color-mix(in srgb, var(--color-primary) 67%, transparent);
}

.login-container::before {
    content: "";
    position: absolute;
    width: 520px;
    height: 520px;
    left: 50%;
    top: 50%;
    transform: translate(-70%, -50%);
    background-image: url("/tienda-1024.png");
    background-repeat: no-repeat;
    background-size: contain;
    background-position: center;
    opacity: 0.12;
    pointer-events: none;
}

.login-card {
    background: color-mix(in srgb, var(--color-surface) 75%, transparent);
    padding: 2rem;
    border-radius: 12px;
    box-shadow: 0 10px 40px rgba(var(--color-shadow-rgb), 0.2);
    width: 100%;
    max-width: 400px;
    backdrop-filter: blur(4px);
}

h2 {
    margin: 0 0 1.5rem;
    text-align: center;
    color: var(--color-text);
}

.form-group {
    margin-bottom: 1rem;
}

label {
    display: block;
    margin-bottom: 0.5rem;
    color: var(--color-text);
    font-weight: 500;
}

input {
    width: 100%;
    padding: 0.75rem;
    border: 1px solid var(--color-border);
    border-radius: 6px;
    font-size: 1rem;
    box-sizing: border-box;
    background: var(--color-surface);
    color: var(--color-text);
}

input:focus {
    outline: none;
    border-color: var(--color-primary);
}

button {
    width: 100%;
    padding: 0.75rem;
    background: var(--color-primary);
    color: var(--color-on-primary);
    border: none;
    border-radius: 6px;
    font-size: 1rem;
    font-weight: 500;
    cursor: pointer;
    margin-top: 0.5rem;
}

button:hover:not(:disabled) {
    background: var(--color-secondary);
}

button:disabled {
    opacity: 0.6;
    cursor: not-allowed;
}

.error-message {
    color: var(--color-danger);
    margin-bottom: 1rem;
    padding: 0.75rem;
    background: color-mix(in srgb, var(--color-danger) 12%, var(--color-surface));
    border-radius: 6px;
    text-align: center;
}

.success-message {
    color: var(--color-success);
    margin-bottom: 1rem;
    padding: 0.75rem;
    background: color-mix(in srgb, var(--color-success) 12%, var(--color-surface));
    border-radius: 6px;
    text-align: center;
}

/* La ruta se muestra como bloque y no centrada: es larga, tiene que partir
   sin empujar la tarjeta y se lee mejor alineada al margen. */
.ruta-previa {
    display: block;
    margin-top: 0.5rem;
    font-family: ui-monospace, "Cascadia Mono", Consolas, monospace;
    font-size: 0.8rem;
    text-align: left;
    overflow-wrap: anywhere;
}

.fade-slide-enter-active {
    transition: opacity 0.45s ease, transform 0.45s ease;
}

.fade-slide-leave-active {
    transition: opacity 0.2s ease, transform 0.2s ease;
}

.fade-slide-enter-from {
    opacity: 0;
    transform: translateY(24px);
}

.fade-slide-leave-to {
    opacity: 0;
    transform: translateY(12px);
}

</style>
