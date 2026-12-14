<script lang="ts">
  import {
    FONT_OPTIONS,
    EDITOR_FONT_OPTIONS,
    type AppSettings,
    type PillStyle,
    type ThemeMode,
  } from "./settings";

  let {
    settings = $bindable(),
    onReset = () => {},
    onClose = () => {},
  }: {
    settings: AppSettings;
    onReset?: () => void;
    onClose?: () => void;
  } = $props();

  const themes: { id: ThemeMode; label: string }[] = [
    { id: "light", label: "Light" },
    { id: "dark", label: "Dark" },
  ];
  const pillStyles: { id: PillStyle; label: string }[] = [
    { id: "vivid", label: "Vivid" },
    { id: "soft", label: "Soft" },
    { id: "outline", label: "Outline" },
  ];
</script>

<div class="backdrop" role="presentation" onclick={onClose}>
  <div
    class="dialog"
    role="dialog"
    aria-label="Settings"
    aria-modal="true"
    tabindex="-1"
    onclick={(e) => e.stopPropagation()}
    onkeydown={() => {}}
  >
    <header class="head">
      <h2>Settings</h2>
      <button type="button" class="close" title="Close" onclick={onClose}>✕</button>
    </header>

    <div class="body">
      <section>
        <h3>Appearance</h3>
        <div class="field">
          <span>Theme</span>
          <div class="segmented">
            {#each themes as t}
              <button
                type="button"
                class:active={settings.theme === t.id}
                onclick={() => (settings.theme = t.id)}
              >
                {t.label}
              </button>
            {/each}
          </div>
        </div>
        <label class="field">
          <span>Output font family</span>
          <select bind:value={settings.outputFont}>
            {#each FONT_OPTIONS as font}
              <option value={font.value}>{font.label}</option>
            {/each}
          </select>
        </label>
        <label class="field range">
          <span>Output font size</span>
          <input type="range" min="11" max="28" step="1" bind:value={settings.outputFontSize} />
          <span class="value">{settings.outputFontSize}px</span>
        </label>
        <div
          class="sample"
          style={`font-family:${settings.outputFont};font-size:${settings.outputFontSize}px`}
        >
          <span class="s-var">Q</span> = μ · b · √(2g) · H
          <sup class="s-frac"><span>3</span><span class="bar"></span><span>2</span></sup>
          = 79.26 m<sup>3</sup>/s
        </div>
        <label class="check">
          <input type="checkbox" bind:checked={settings.showSubstituted} />
          <span>Show substituted formula before the result</span>
        </label>
      </section>

      <section>
        <h3>Editor</h3>
        <label class="field">
          <span>Editor font family</span>
          <select bind:value={settings.editorFont}>
            {#each EDITOR_FONT_OPTIONS as font}
              <option value={font.value}>{font.label}</option>
            {/each}
          </select>
        </label>
        <label class="field range">
          <span>Editor font size</span>
          <input type="range" min="10" max="24" step="1" bind:value={settings.editorFontSize} />
          <span class="value">{settings.editorFontSize}px</span>
        </label>
        <div class="field">
          <span>Pill style</span>
          <div class="segmented">
            {#each pillStyles as p}
              <button
                type="button"
                class:active={settings.pillStyle === p.id}
                onclick={() => (settings.pillStyle = p.id)}
              >
                {p.label}
              </button>
            {/each}
          </div>
        </div>
        <label class="check">
          <input type="checkbox" bind:checked={settings.smoothCursor} />
          <span>Smooth cursor animation</span>
        </label>
      </section>

      <section>
        <h3>Keyboard shortcuts</h3>
        <div class="shortcuts">
          <div><kbd>⌘O</kbd><span>Open file</span></div>
          <div><kbd>⌘S</kbd><span>Save</span></div>
          <div><kbd>⌘F</kbd><span>Find in document</span></div>
          <div><kbd>⌘,</kbd><span>Settings</span></div>
          <div><kbd>⌘1 / 2 / 3</kbd><span>Source / Split / Sheet</span></div>
          <div><kbd>Tab</kbd><span>Next suggestion (or 2 spaces)</span></div>
          <div><kbd>Enter</kbd><span>Accept suggestion</span></div>
          <div><kbd>⌘↵</kbd><span>Apply formula popup</span></div>
        </div>
      </section>

      <section>
        <h3>About</h3>
        <p class="about">
          <strong>MathMark 0.1.0</strong> — engineering calculation notebook with
          unit-aware formulas, tables and plots. Documents are plain Git-friendly
          <code>.calc.md</code> files. Formulas are typeset with KaTeX.
        </p>
      </section>
    </div>

    <footer class="foot">
      <button type="button" onclick={onReset}>Reset to defaults</button>
      <button type="button" class="primary" onclick={onClose}>Done</button>
    </footer>
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 300;
    background: rgba(15, 23, 42, 0.32);
    backdrop-filter: blur(2px);
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .dialog {
    background: var(--panel, #fff);
    color: var(--text, #1a1a1a);
    border-radius: 12px;
    box-shadow: 0 24px 70px rgba(0, 0, 0, 0.28);
    width: min(580px, calc(100vw - 32px));
    max-height: calc(100vh - 64px);
    display: flex;
    flex-direction: column;
    overflow: hidden;
    outline: none;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 14px 18px;
    border-bottom: 1px solid var(--border, #e5e7eb);
  }
  .head h2 {
    margin: 0;
    font-size: 16px;
  }
  .close {
    border: none;
    background: none;
    cursor: pointer;
    font-size: 15px;
    color: var(--muted, #666);
    padding: 4px 6px;
    border-radius: 4px;
  }
  .close:hover {
    background: var(--hover, #f0f0f0);
  }
  .body {
    padding: 6px 18px 12px;
    overflow: auto;
  }
  section {
    padding: 12px 0;
    border-bottom: 1px solid var(--border-soft, #f0f0f0);
  }
  section:last-child {
    border-bottom: none;
  }
  h3 {
    margin: 0 0 10px;
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--muted, #888);
  }
  .field {
    display: grid;
    grid-template-columns: 150px 1fr;
    align-items: center;
    gap: 10px;
    margin: 8px 0;
    font-size: 13px;
  }
  .field.range {
    grid-template-columns: 150px 1fr 48px;
  }
  select {
    font-size: 13px;
    padding: 5px 8px;
    border: 1px solid var(--border, #ccc);
    border-radius: 5px;
    background: var(--input-bg, #fff);
    color: var(--text, #1a1a1a);
  }
  input[type="range"] {
    width: 100%;
  }
  .value {
    font-family: ui-monospace, monospace;
    font-size: 12px;
    color: var(--muted, #666);
    text-align: right;
  }
  .segmented {
    display: flex;
    border: 1px solid var(--border, #ccc);
    border-radius: 6px;
    overflow: hidden;
    width: fit-content;
  }
  .segmented button {
    border: none;
    background: var(--panel, #fff);
    color: var(--text, #1a1a1a);
    padding: 4px 12px;
    font-size: 12px;
    cursor: pointer;
  }
  .segmented button + button {
    border-left: 1px solid var(--border, #ccc);
  }
  .segmented button.active {
    background: #2563eb;
    color: #fff;
  }
  .check {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 13px;
    margin-top: 10px;
  }
  .sample {
    border: 1px solid var(--border, #e5e7eb);
    border-radius: 6px;
    background: var(--panel-alt, #fafbff);
    padding: 10px 12px;
    margin: 10px 0 4px;
    color: var(--text, #1a1a1a);
    white-space: nowrap;
    overflow: auto;
  }
  .s-var {
    font-style: italic;
  }
  .s-frac {
    display: inline-flex;
    flex-direction: column;
    align-items: center;
    vertical-align: middle;
    font-size: 0.68em;
    line-height: 1;
  }
  .s-frac .bar {
    display: block;
    width: 100%;
    height: 1px;
    background: currentColor;
    margin: 1px 0;
  }
  .shortcuts {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 5px 18px;
    font-size: 12px;
    color: var(--muted, #555);
  }
  .shortcuts div {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  kbd {
    font-family: ui-monospace, monospace;
    font-size: 11px;
    background: var(--panel-alt, #f3f4f6);
    border: 1px solid var(--border, #e5e7eb);
    border-radius: 4px;
    padding: 1px 5px;
    white-space: nowrap;
    color: var(--text, #1a1a1a);
  }
  .about {
    margin: 0;
    font-size: 13px;
    color: var(--muted, #555);
    line-height: 1.5;
  }
  .about code {
    font-family: ui-monospace, monospace;
    font-size: 12px;
    background: var(--panel-alt, #f3f4f6);
    padding: 1px 4px;
    border-radius: 3px;
  }
  .foot {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    padding: 12px 18px;
    border-top: 1px solid var(--border, #e5e7eb);
    background: var(--panel-alt, #fafafa);
  }
  .foot button {
    padding: 5px 14px;
    border: 1px solid var(--border, #ccc);
    border-radius: 5px;
    background: var(--panel, #fff);
    color: var(--text, #1a1a1a);
    cursor: pointer;
    font-size: 13px;
  }
  .foot button:hover {
    background: var(--hover, #f0f0f0);
  }
  .foot .primary {
    background: #2563eb;
    border-color: #2563eb;
    color: #fff;
  }
  .foot .primary:hover {
    background: #1d4ed8;
  }
</style>
