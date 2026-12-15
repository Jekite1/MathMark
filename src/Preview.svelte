<script lang="ts">
  import type { Projection } from "./types";
  import Table from "./Table.svelte";
  import { tex, texDisplay, varTex } from "./math";

  let {
    projection,
    showSubstituted = true,
    onEditDefinition = () => {},
    onEditCell = () => {},
    onReplaceText = () => {},
    onTableStyle = () => {},
    onAlignText = () => {},
  }: {
    projection: Projection;
    showSubstituted?: boolean;
    onEditDefinition?: (start: number, end: number, name: string, x: number, y: number) => void;
    onEditCell?: (
      start: number,
      end: number,
      label: string,
      formula: boolean,
      x: number,
      y: number,
    ) => void;
    onReplaceText?: (start: number, end: number, text: string) => void;
    onTableStyle?: (start: number, layout: string, align: string) => void;
    onAlignText?: (align: string, blockStart?: number) => void;
  } = $props();

  // In-place (Word-like) editing of headings and paragraphs.
  let inline = $state<{
    start: number;
    end: number;
    text: string;
    align: string;
  } | null>(null);
  let inlineEl: HTMLTextAreaElement | undefined = $state();

  function startInline(start: number, end: number, text: string, align = "left") {
    inline = { start, end, text, align };
  }

  /** Wrap the current selection in the inline textarea (per-character formatting). */
  function wrapInline(prefix: string, suffix: string, placeholder = "text") {
    if (!inline || !inlineEl) return;
    const s = inlineEl.selectionStart;
    const e = inlineEl.selectionEnd;
    const selected = inline.text.slice(s, e) || placeholder;
    const next = inline.text.slice(0, s) + prefix + selected + suffix + inline.text.slice(e);
    inline = { ...inline, text: next };
    const anchor = s + prefix.length;
    const head = anchor + selected.length;
    requestAnimationFrame(() => {
      inlineEl?.focus();
      inlineEl?.setSelectionRange(anchor, head);
    });
  }

  const INLINE_SIZES = [12, 14, 16, 18, 20, 24, 28, 32, 40];
  const INLINE_ALIGN = ["left", "center", "right", "justify"];
  const ALIGN_LABEL: Record<string, string> = {
    left: "Left",
    center: "Center",
    right: "Right",
    justify: "Justify",
  };

  function commitInline() {
    if (inline) {
      onReplaceText(inline.start, inline.end, inline.text);
      inline = null;
    }
  }

  function cancelInline() {
    inline = null;
  }

  function focusInline(node: HTMLTextAreaElement) {
    inlineEl = node;
    queueMicrotask(() => {
      node.focus();
      node.setSelectionRange(node.value.length, node.value.length);
    });
  }

  // Render the common inline markdown attributes inside prose. Only a small
  // allow-list of inline HTML is re-enabled after escaping (font sizes,
  // underline, strikethrough).
  function inlineMarkdown(s: string): string {
    const esc = s
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;");
    return esc
      .replace(
        /&lt;span style="font-size:\s*(\d+(?:\.\d+)?)(px|pt|em|%)"&gt;/g,
        '<span style="font-size:$1$2">',
      )
      .replace(/&lt;\/span&gt;/g, "</span>")
      .replace(/&lt;(\/?)(u|s|sup|sub)&gt;/g, "<$1$2>")
      .replace(/~~([^~]+)~~/g, "<s>$1</s>")
      .replace(/\*\*([^*]+)\*\*/g, "<strong>$1</strong>")
      .replace(/(^|[^*])\*([^*\s][^*]*?)\*/g, "$1<em>$2</em>")
      .replace(/`([^`]+)`/g, "<code>$1</code>");
  }
</script>

<div class="preview">
  {#if projection.diagnostics.length > 0}
    <div class="diagnostics">
      {#each projection.diagnostics as d}
        <div class="diag">⚠ {d.message}</div>
      {/each}
    </div>
  {/if}

  {#each projection.blocks as block}
    {#if block.type === "heading"}
      {#if inline && inline.start === block.start && block.end > block.start}
        <div class="inline-tools" role="toolbar" aria-label="Inline formatting">
          {#each [["**", "**", "bold", "B", ""], ["*", "*", "italic", "I", ""], ["<u>", "</u>", "text", "U", ""], ["<span style=\"font-size:18px\">", "</span>", "text", "18px", ""]] as [pre, suf, ph, label, cls]}
            <button type="button" title={ph} class={cls} onmousedown={(e) => e.preventDefault()} onclick={() => wrapInline(pre, suf, ph)}>{label}</button>
          {/each}
          <select
            aria-label="Font size"
            value=""
            onmousedown={(e) => e.stopPropagation()}
            onchange={(e) => {
              const v = e.currentTarget.value;
              if (v) wrapInline(`<span style="font-size:${v}px">`, "</span>", "text");
              e.currentTarget.value = "";
            }}
          >
            <option value="">Size</option>
            {#each INLINE_SIZES as size}
              <option value={size}>{size}px</option>
            {/each}
          </select>
          {#each INLINE_ALIGN as a}
            <button
              type="button"
              title={`Align ${a}`}
              class:active={block.align === a}
              onmousedown={(e) => e.preventDefault()}
              onclick={() => {
                if (inline) onReplaceText(block.start, block.end, inline.text);
                onAlignText(a, block.start);
                inline = null;
              }}
            >{ALIGN_LABEL[a]}</button>
          {/each}
        </div>
        <textarea
          class="inline-text heading h{block.level}"
          style={`text-align:${block.align}`}
          bind:value={inline.text}
          rows={1}
          use:focusInline
          onkeydown={(e) => {
            if (e.key === "Enter" && !e.shiftKey) {
              e.preventDefault();
              commitInline();
            } else if (e.key === "Escape") {
              e.preventDefault();
              cancelInline();
            }
          }}
          onblur={commitInline}
        ></textarea>
      {:else if block.end > block.start}
        <button
          type="button"
          class="text-block heading h{block.level} align-{block.align}"
          data-edit-trigger
          title="Click to edit"
          style={`text-align:${block.align}`}
          onclick={() => startInline(block.start, block.end, block.text, block.align)}
        >
          {@html inlineMarkdown(block.text)}
        </button>
      {:else}
        <svelte:element this={`h${block.level}`} style={`text-align:${block.align}`}
          >{@html inlineMarkdown(block.text)}</svelte:element
        >
      {/if}
    {:else if block.type === "paragraph"}
      {#if inline && inline.start === block.start && block.end > block.start}
        <div class="inline-tools" role="toolbar" aria-label="Inline formatting">
          {#each [["**", "**", "bold", "B"], ["*", "*", "italic", "I"], ["<u>", "</u>", "text", "U"]] as [pre, suf, ph, label]}
            <button type="button" title={ph} onmousedown={(e) => e.preventDefault()} onclick={() => wrapInline(pre, suf, ph)}>{label}</button>
          {/each}
          <select
            aria-label="Font size"
            value=""
            onmousedown={(e) => e.stopPropagation()}
            onchange={(e) => {
              const v = e.currentTarget.value;
              if (v) wrapInline(`<span style="font-size:${v}px">`, "</span>", "text");
              e.currentTarget.value = "";
            }}
          >
            <option value="">Size</option>
            {#each INLINE_SIZES as size}
              <option value={size}>{size}px</option>
            {/each}
          </select>
          {#each INLINE_ALIGN as a}
            <button
              type="button"
              title={`Align ${a}`}
              class:active={block.align === a}
              onmousedown={(e) => e.preventDefault()}
              onclick={() => {
                if (inline) onReplaceText(block.start, block.end, inline.text);
                onAlignText(a, block.start);
                inline = null;
              }}
            >{ALIGN_LABEL[a]}</button>
          {/each}
        </div>
        <textarea
          class="inline-text para"
          style={`text-align:${block.align}`}
          bind:value={inline.text}
          rows={2}
          use:focusInline
          onkeydown={(e) => {
            if (e.key === "Enter" && !e.shiftKey) {
              e.preventDefault();
              commitInline();
            } else if (e.key === "Escape") {
              e.preventDefault();
              cancelInline();
            }
          }}
          onblur={commitInline}
        ></textarea>
      {:else if block.end > block.start}
        <button
          type="button"
          class="text-block para"
          data-edit-trigger
          title="Click to edit"
          style={`text-align:${block.align}`}
          onclick={() => startInline(block.start, block.end, block.text, block.align)}
        >
          {@html inlineMarkdown(block.text)}
        </button>
      {:else}
        <p style={`text-align:${block.align}`}>{@html inlineMarkdown(block.text)}</p>
      {/if}
    {:else if block.type === "definition"}
      <button
        type="button"
        class="def"
        data-edit-trigger
        title="Click to edit"
        onclick={(e) =>
          onEditDefinition(block.start, block.end, block.name, e.clientX, e.clientY)}
      >
        {#if block.formula !== null}
          <div class="def-line">
            <span class="def-name">{@html varTex(block.name)}</span>
            <span class="eq">=</span>
            <span class="math">{@html texDisplay(block.formula)}</span>
          </div>
          {#if showSubstituted}
            <div class="def-line sub">
              <span class="eq">=</span>
              <span class="math">{@html texDisplay(block.substituted ?? "")}</span>
            </div>
          {/if}
          <div class="def-line res">
            <span class="eq">=</span>
            <span class="math result">{@html texDisplay(block.value_latex)}</span>
          </div>
          {#if block.deps.length > 0}
            <div class="def-deps">uses {block.deps.join(", ")}</div>
          {/if}
        {:else}
          <div class="def-line">
            <span class="def-name">{@html varTex(block.name)}</span>
            <span class="eq">=</span>
            <span class="math result">{@html texDisplay(block.value_latex)}</span>
          </div>
        {/if}
      </button>
    {:else if block.type === "table"}
      <Table
        table={block.table}
        {onEditCell}
        onStyleChange={(layout, align) => onTableStyle(block.table.start, layout, align)}
      />
    {:else if block.type === "plot"}
      <section class="plot">{@html block.svg}</section>
    {/if}
  {/each}
</div>

<style>
  .preview {
    padding: 1.25rem 1.75rem;
    overflow: auto;
    font-family: var(--output-font);
    font-size: var(--output-size);
    line-height: 1.55;
    color: var(--text, #1a1a1a);
  }
  :global(h1), :global(h2), :global(h3), :global(h4), :global(h5), :global(h6) {
    color: var(--text);
  }
  :global(h1) {
    font-size: 1.55em;
    margin: 1.2rem 0 0.5rem;
  }
  :global(h2) {
    font-size: 1.2em;
    margin: 1rem 0 0.4rem;
  }
  :global(h3) {
    font-size: 1.05em;
    margin: 0.8rem 0 0.3rem;
  }
  p {
    margin: 0.4rem 0;
    color: var(--muted, #444);
  }
  :global(.preview strong) {
    font-weight: 700;
    color: var(--text, #1a1a1a);
  }
  :global(.preview em) {
    font-style: italic;
  }
  :global(.preview code) {
    font-family: ui-monospace, "SF Mono", Menlo, monospace;
    font-size: 0.9em;
    background: var(--panel-alt, #f3f4f6);
    border: 1px solid var(--border-soft, #e8ecf2);
    border-radius: 4px;
    padding: 0.5px 4px;
  }
  .text-block {
    all: unset;
    display: block;
    box-sizing: border-box;
    width: 100%;
    cursor: text;
    border-radius: 5px;
    margin: 0.25rem 0;
    padding: 2px 6px;
    color: inherit;
    text-align: left;
    transition: background 0.12s;
  }
  .text-block:hover {
    background: var(--hover-soft, #f3f6ff);
    outline: 1px dashed var(--border, #cbd5e1);
  }
  .text-block.heading {
    font-weight: 700;
    line-height: 1.3;
  }
  .text-block.heading.h1 {
    font-size: 1.55em;
    margin: 0.9rem 0 0.4rem;
  }
  .text-block.heading.h2 {
    font-size: 1.2em;
    margin: 0.8rem 0 0.3rem;
  }
  .text-block.heading.h3 {
    font-size: 1.05em;
    margin: 0.7rem 0 0.25rem;
  }
  .text-block.para {
    color: var(--muted, #444);
  }
  .inline-tools {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 2px;
    margin-top: 0.25rem;
    padding: 3px;
    width: fit-content;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--panel-alt);
  }
  .inline-tools button,
  .inline-tools select {
    border: none;
    background: transparent;
    color: var(--text);
    font-size: 11.5px;
    padding: 2px 6px;
    border-radius: 4px;
    cursor: pointer;
  }
  .inline-tools button:hover,
  .inline-tools select:hover {
    background: var(--hover);
  }
  .inline-tools button.active {
    background: var(--accent);
    color: var(--accent-fg);
  }
  .inline-text {
    display: block;
    box-sizing: border-box;
    width: 100%;
    font: inherit;
    font-family: inherit;
    color: var(--text, #1a1a1a);
    background: var(--input-bg, #fff);
    border: 1px solid #6b9cf5;
    border-radius: 6px;
    padding: 4px 8px;
    margin: 0.25rem 0;
    outline: none;
    box-shadow: 0 0 0 3px rgba(59, 130, 246, 0.15);
    resize: none;
    overflow: hidden;
  }
  .inline-text.heading {
    font-weight: 700;
    line-height: 1.3;
  }
  .inline-text.heading.h1 {
    font-size: 1.55em;
  }
  .inline-text.heading.h2 {
    font-size: 1.2em;
  }
  .inline-text.heading.h3 {
    font-size: 1.05em;
  }
  .def {
    font-family: inherit;
    margin: 0.45rem 0;
    padding: 6px 10px;
    border-radius: 7px;
    border: 1px solid transparent;
    background: none;
    font-size: inherit;
    cursor: pointer;
    text-align: left;
    display: block;
    width: 100%;
    color: inherit;
    transition:
      background 0.12s,
      border-color 0.12s;
  }
  .def:hover {
    background: var(--hover-soft, #f5f7ff);
    border-color: var(--border, #dbe3fb);
  }
  .def .eq {
    margin: 0 0.55em;
    color: var(--muted, #9aa0aa);
    font-family: ui-monospace, monospace;
    font-size: 0.9em;
    align-self: center;
  }
  .def-line {
    display: flex;
    align-items: baseline;
    flex-wrap: wrap;
    min-height: 1.65em;
  }
  .def-name {
    font-style: italic;
    font-size: 1.04em;
  }
  .def-line .math :global(.katex) {
    font-size: 1.06em;
  }
  .def-line .math :global(.katex-display) {
    display: inline-block;
    margin: 0;
    text-align: left;
  }
  .def-line.sub {
    color: var(--muted);
  }
  .def-line.res {
    font-weight: 600;
  }
  .def-line .result :global(.katex) {
    color: var(--result-color, #0b5e2e);
  }
  .def-deps {
    font-size: 0.72em;
    color: var(--muted);
    font-family: ui-monospace, monospace;
    padding-left: 0.2em;
    margin-top: 1px;
  }
  .diagnostics {
    border: 1px solid var(--error-border, #f0c0c0);
    background: var(--error-bg, #fff0f0);
    border-radius: 4px;
    padding: 0.5rem 0.75rem;
    margin-bottom: 1rem;
  }
  .diag {
    color: var(--error-text, #991b1b);
    font-family: ui-monospace, monospace;
    font-size: 13px;
  }
  .plot :global(svg) {
    max-width: 100%;
    height: auto;
  }
</style>
