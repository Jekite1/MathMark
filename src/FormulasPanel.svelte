<script lang="ts">
  import { SNIPPET_GROUPS, type Snippet } from "./snippets";

  let {
    onInsert = () => {},
    onClose = () => {},
  }: {
    onInsert?: (code: string) => void;
    onClose?: () => void;
  } = $props();

  const FAV_KEY = "mathmark.favorites";
  const CUSTOM_KEY = "mathmark.customSnippets";

  function loadIds(): string[] {
    try {
      const raw = localStorage.getItem(FAV_KEY);
      return raw ? (JSON.parse(raw) as string[]) : [];
    } catch {
      return [];
    }
  }
  function loadCustom(): Snippet[] {
    try {
      const raw = localStorage.getItem(CUSTOM_KEY);
      return raw ? (JSON.parse(raw) as Snippet[]) : [];
    } catch {
      return [];
    }
  }

  let favorites = $state<string[]>(loadIds());
  let custom = $state<Snippet[]>(loadCustom());
  let query = $state("");
  let showAdd = $state(false);
  let newLabel = $state("");
  let newHint = $state("");
  let newCode = $state("");

  function persist() {
    try {
      localStorage.setItem(FAV_KEY, JSON.stringify(favorites));
      localStorage.setItem(CUSTOM_KEY, JSON.stringify(custom));
    } catch {
      // ignore storage errors
    }
  }

  function toggleFav(e: MouseEvent, id: string) {
    e.stopPropagation();
    favorites = favorites.includes(id)
      ? favorites.filter((x) => x !== id)
      : [...favorites, id];
    persist();
  }

  function addCustom() {
    const label = newLabel.trim();
    const code = newCode.trim();
    if (!label || !code) return;
    const item: Snippet = {
      id: `custom-${Date.now()}`,
      label,
      hint: newHint.trim() || code.split("\n")[0].slice(0, 40),
      code: code.endsWith("\n") ? code : `${code}\n`,
    };
    custom = [...custom, item];
    persist();
    newLabel = "";
    newHint = "";
    newCode = "";
    showAdd = false;
  }

  function removeCustom(e: MouseEvent, id: string) {
    e.stopPropagation();
    custom = custom.filter((s) => s.id !== id);
    persist();
  }

  const allSnippets = $derived.by(() => {
    const seen = new Set<string>();
    const out: Snippet[] = [];
    for (const g of SNIPPET_GROUPS) {
      for (const s of g.items) {
        if (!seen.has(s.id)) {
          seen.add(s.id);
          out.push(s);
        }
      }
    }
    for (const s of custom) {
      if (!seen.has(s.id)) {
        seen.add(s.id);
        out.push(s);
      }
    }
    return out;
  });

  const q = $derived(query.trim().toLowerCase());
  const matches = (s: Snippet) =>
    !q ||
    s.label.toLowerCase().includes(q) ||
    s.hint.toLowerCase().includes(q) ||
    s.code.toLowerCase().includes(q);

  const favoriteItems = $derived(
    favorites
      .map((id) => allSnippets.find((s) => s.id === id))
      .filter((s): s is Snippet => !!s && matches(s)),
  );
  const groups = $derived([
    ...SNIPPET_GROUPS.map((g) => ({
      title: g.title,
      items: g.items.filter(matches),
    })),
    {
      title: "Custom formulas",
      items: custom.filter(matches),
    },
  ].filter((g) => g.items.length > 0));
</script>

<div class="panel" onclick={(e) => e.stopPropagation()} role="presentation">
  <div class="panel-head">
    <input
      class="search"
      placeholder="Search formulas…"
      bind:value={query}
      onkeydown={(e) => {
        if (e.key === "Escape") onClose();
      }}
    />
    <button type="button" class="close" title="Close" onclick={onClose}>✕</button>
  </div>

  <div class="scroll">
    {#if favoriteItems.length > 0}
      <div class="group">
        <div class="group-title">★ Favorites</div>
        {#each favoriteItems as item}
          <div class="row">
            <button type="button" class="snippet" onclick={() => onInsert(item.code)}>
              <span class="label">{item.label}</span>
              <span class="hint">{item.hint}</span>
            </button>
            <button
              type="button"
              class="star active"
              title="Remove from favorites"
              onclick={(e) => toggleFav(e, item.id)}
            >
              ★
            </button>
          </div>
        {/each}
      </div>
    {/if}

    {#each groups as group}
      <div class="group">
        <div class="group-title">{group.title}</div>
        {#each group.items as item}
          <div class="row">
            <button type="button" class="snippet" onclick={() => onInsert(item.code)}>
              <span class="label">{item.label}</span>
              <span class="hint">{item.hint}</span>
            </button>
            {#if item.id.startsWith("custom-")}
              <button
                type="button"
                class="star"
                title="Delete custom formula"
                onclick={(e) => removeCustom(e, item.id)}
              >
                🗑
              </button>
            {:else}
              <button
                type="button"
                class="star"
                class:active={favorites.includes(item.id)}
                title={favorites.includes(item.id) ? "Remove from favorites" : "Add to favorites"}
                onclick={(e) => toggleFav(e, item.id)}
              >
                {favorites.includes(item.id) ? "★" : "☆"}
              </button>
            {/if}
          </div>
        {/each}
      </div>
    {/each}

    {#if groups.length === 0 && favoriteItems.length === 0}
      <div class="empty">No formulas match “{query}”.</div>
    {/if}

    <div class="custom-block">
      {#if showAdd}
        <div class="add-form">
          <input placeholder="Name" bind:value={newLabel} />
          <input placeholder="Short hint (optional)" bind:value={newHint} />
          <textarea rows="4" placeholder="MathMark code…" bind:value={newCode}></textarea>
          <div class="add-actions">
            <button type="button" onclick={() => (showAdd = false)}>Cancel</button>
            <button type="button" class="primary" onclick={addCustom}>Save formula</button>
          </div>
        </div>
      {:else}
        <button type="button" class="add-btn" onclick={() => (showAdd = true)}>
          + Add custom formula
        </button>
      {/if}
    </div>
  </div>
</div>

<style>
  .panel {
    position: absolute;
    top: calc(100% + 6px);
    left: 0;
    z-index: 150;
    background: var(--panel, #fff);
    color: var(--text, #1a1a1a);
    border: 1px solid var(--border, #ccc);
    border-radius: 10px;
    box-shadow: 0 12px 34px rgba(0, 0, 0, 0.18);
    width: 360px;
    max-height: min(75vh, 620px);
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }
  .panel-head {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 8px;
    border-bottom: 1px solid var(--border-soft, #eee);
  }
  .search {
    flex: 1;
    font-size: 13px;
    padding: 5px 8px;
    border: 1px solid var(--border, #ccc);
    border-radius: 6px;
    background: var(--input-bg, #fff);
    color: var(--text, #1a1a1a);
    outline: none;
  }
  .search:focus {
    border-color: #6b9cf5;
    box-shadow: 0 0 0 2px rgba(59, 130, 246, 0.15);
  }
  .close {
    border: none;
    background: none;
    color: var(--muted, #666);
    cursor: pointer;
    font-size: 13px;
    padding: 4px 6px;
    border-radius: 4px;
  }
  .close:hover {
    background: var(--hover, #f0f0f0);
  }
  .scroll {
    overflow: auto;
    padding: 6px 6px 10px;
  }
  .group + .group {
    margin-top: 6px;
    border-top: 1px solid var(--border-soft, #eee);
    padding-top: 6px;
  }
  .group-title {
    font-size: 10px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--muted, #888);
    padding: 4px 8px 3px;
    font-weight: 700;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 2px;
  }
  .snippet {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    border: none;
    background: none;
    color: inherit;
    padding: 5px 8px;
    border-radius: 5px;
    text-align: left;
    cursor: pointer;
  }
  .snippet:hover {
    background: var(--hover-soft, #f0f4ff);
  }
  .label {
    font-size: 13px;
  }
  .hint {
    font-size: 11px;
    color: var(--muted, #888);
    font-family: ui-monospace, monospace;
  }
  .star {
    border: none;
    background: none;
    color: var(--muted);
    cursor: pointer;
    font-size: 14px;
    padding: 4px 6px;
    border-radius: 4px;
  }
  .star:hover {
    background: var(--hover, #f0f0f0);
    color: #f59e0b;
  }
  .star.active {
    color: #f59e0b;
  }
  .empty {
    padding: 14px 10px;
    font-size: 13px;
    color: var(--muted, #888);
    text-align: center;
  }
  .custom-block {
    margin-top: 8px;
    border-top: 1px solid var(--border-soft, #eee);
    padding: 8px 4px 0;
  }
  .add-btn {
    width: 100%;
    border: 1px dashed var(--border, #ccc);
    background: none;
    color: var(--muted, #555);
    padding: 6px;
    border-radius: 6px;
    cursor: pointer;
    font-size: 12px;
  }
  .add-btn:hover {
    background: var(--hover-soft, #f0f4ff);
    color: var(--text, #1a1a1a);
  }
  .add-form {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .add-form input,
  .add-form textarea {
    font-size: 12px;
    padding: 5px 7px;
    border: 1px solid var(--border, #ccc);
    border-radius: 5px;
    background: var(--input-bg, #fff);
    color: var(--text, #1a1a1a);
    font-family: inherit;
  }
  .add-form textarea {
    font-family: ui-monospace, monospace;
    resize: vertical;
  }
  .add-actions {
    display: flex;
    justify-content: flex-end;
    gap: 6px;
  }
  .add-actions button {
    font-size: 12px;
    padding: 4px 10px;
    border: 1px solid var(--border, #ccc);
    border-radius: 5px;
    background: var(--panel, #fff);
    color: var(--text, #1a1a1a);
    cursor: pointer;
  }
  .add-actions .primary {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--accent-fg);
  }
</style>
