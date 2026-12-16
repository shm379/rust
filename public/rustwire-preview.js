// Progressive enhancement: standard GET form remains the fallback.
document.addEventListener("submit", async (event) => {
    const form = event.target;
    if (!(form instanceof HTMLFormElement) || form.id !== "rustwire-counter") return;
    const button = event.submitter;
    if (!(button instanceof HTMLButtonElement) || button.name !== "count") return;
    event.preventDefault();
    const page = new URL(form.action, location.href);
    page.searchParams.set("count", button.value);
    if (form.dataset.pending) return;
    form.dataset.pending = "1";
    const fragment = new URL("/rustwire-preview/fragment", location.origin);
    fragment.search = page.search;
    try {
        const response = await fetch(fragment, { headers: { Accept: "text/html" } });
        if (!response.ok) throw new Error("Fragment request failed");
        const template = document.createElement("template");
        template.innerHTML = await response.text();
        const replacement = template.content.firstElementChild;
        if (!(replacement instanceof HTMLFormElement) || replacement.id !== form.id) throw new Error("Unexpected fragment");
        const buttons = Array.from(form.querySelectorAll("button"));
        const focused = buttons.indexOf(document.activeElement);
        form.replaceWith(replacement);
        if (focused >= 0) replacement.querySelectorAll("button")[focused]?.focus();
        history.replaceState(null, "", page);
    } catch {
        location.assign(page);
    } finally {
        delete form.dataset.pending;
    }
});
