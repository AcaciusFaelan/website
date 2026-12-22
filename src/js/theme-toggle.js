const KEY = "theme";
const root = document.documentElement;
const btn = document.getElementById("theme-toggle");
const mq = matchMedia("(prefers-color-scheme: dark)");

const readSaved = () => {
  try {
    const v = localStorage.getItem(KEY);
    return v === "light" || v === "dark" ? v : null;
  } catch {
    return null;
  }
};

const apply = (theme, persist = false) => {
  root.dataset.theme = theme;
  root.style.colorScheme = theme;
  btn.setAttribute("aria-pressed", String(theme === "dark"));
  btn.textContent = theme === "dark" ? "Light mode" : "Dark mode";
  if (persist) {
    try {
      localStorage.setItem(KEY, theme);
    } catch {}
  }
};

// Sync button state with the theme already set in <head>
apply(root.dataset.theme === "dark" ? "dark" : "light");

// Manual toggle (becomes an explicit override)
btn.addEventListener("click", () => {
  const next = root.dataset.theme === "dark" ? "light" : "dark";
  apply(next, true);
});

// Live OS sync only while the user hasn't manually overridden it
mq.addEventListener("change", (e) => {
  if (!readSaved()) apply(e.matches ? "dark" : "light");
});

// Optional: sync across open tabs
addEventListener("storage", (e) => {
  if (e.key !== KEY) return;
  const theme =
    e.newValue === "light" || e.newValue === "dark"
      ? e.newValue
      : mq.matches
        ? "dark"
        : "light";
  apply(theme);
});
