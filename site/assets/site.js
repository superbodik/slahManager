(async () => {
  const fallback = "https://github.com/superbodik/slahManager/releases/latest";
  const links = document.querySelectorAll("[data-download]");
  const versions = document.querySelectorAll("[data-version]");
  const sizes = document.querySelectorAll("[data-size]");

  links.forEach((link) => { link.href = fallback; });

  try {
    const response = await fetch("/updates/manifest.json", { cache: "no-cache" });
    if (!response.ok) return;
    const manifest = await response.json();
    const app = manifest && manifest.app;
    if (!app || !app.url || !app.version) return;

    const url = new URL(app.url);
    if (url.protocol !== "https:" || url.hostname !== location.hostname.replace(/^www\./, "")) return;

    links.forEach((link) => { link.href = url.href; });
    versions.forEach((node) => { node.textContent = "v" + app.version; });
    if (app.size) {
      const megabytes = Math.round(app.size / 1048576);
      sizes.forEach((node) => { node.textContent = node.dataset.size.replace("{0}", megabytes); });
    }
  } catch (error) {
    return;
  }
})();
