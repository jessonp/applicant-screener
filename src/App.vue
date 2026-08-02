<script setup lang="ts"></script>

<template>
  <div class="app-shell">
    <header class="topbar">
      <router-link to="/" class="brand">
        <span class="brand-mark">AS</span>
        <span class="brand-name">Applicant Screener</span>
      </router-link>
      <nav class="topnav">
        <router-link to="/">Hiring Rounds</router-link>
        <router-link to="/settings">Settings</router-link>
      </nav>
    </header>
    <div class="app-main">
      <router-view />
    </div>

    <footer class="app-footer">
      <p>
        Do you like my work? You can
        <a href="https://ko-fi.com/jessonpaloma" target="_blank" rel="noopener">buy me a coffee ☕</a>.
      </p>
    </footer>
  </div>
</template>

<style scoped>
.app-shell {
  display: flex;
  flex-direction: column;
  min-height: 100vh;
}
.app-main {
  flex: 1;
}
.app-footer {
  padding: 0.75rem 2rem;
  border-top: 1px solid var(--color-border);
  background: var(--color-surface);
  text-align: center;
}
.app-footer p {
  margin: 0;
  font-size: 0.82rem;
  color: var(--color-text-muted);
}
.app-footer a {
  color: var(--color-primary);
  font-weight: 550;
}
.topbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0.85rem 2rem;
  border-bottom: 1px solid var(--color-border);
  background: var(--color-surface);
}
.brand {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  text-decoration: none;
  color: var(--color-text);
}
.brand:hover {
  text-decoration: none;
}
.brand-mark {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 30px;
  height: 30px;
  border-radius: 8px;
  background: var(--color-primary);
  color: #ffffff;
  font-size: 0.75rem;
  font-weight: 700;
  letter-spacing: -0.02em;
}
.brand-name {
  font-weight: 650;
  font-size: 0.95rem;
  letter-spacing: -0.01em;
}
.topnav {
  display: flex;
  gap: 1.5rem;
  font-size: 0.85rem;
  font-weight: 550;
}
.topnav a {
  color: var(--color-text-muted);
}
.topnav a:hover,
.topnav a.router-link-exact-active {
  color: var(--color-text);
  text-decoration: none;
}
</style>
