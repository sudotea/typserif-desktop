<script lang="ts">
  let { html }: { html: string } = $props();
</script>

<div class="markdown">{@html html}</div>

<style>
  .markdown {
    line-height: 1.65;
    overflow-wrap: anywhere;
    user-select: text;
  }

  .markdown :global(:is(h1, h2, h3, h4, h5, h6)) {
    margin: 1.4em 0 0.5em;
    font-weight: 650;
    line-height: 1.3;
  }

  .markdown :global(:first-child) {
    margin-top: 0;
  }

  .markdown :global(h1) { font-size: 1.8em; }
  .markdown :global(h2) { font-size: 1.45em; }
  .markdown :global(h3) { font-size: 1.2em; }

  .markdown :global(:is(p, ul, ol, pre, blockquote, table)) {
    margin: 0.8em 0;
  }

  .markdown :global(ul) { list-style: disc; padding-left: 1.6em; }
  .markdown :global(ol) { list-style: decimal; padding-left: 1.6em; }
  .markdown :global(a) { color: var(--color-accent); text-decoration: underline; }
  .markdown :global(img) { max-width: 100%; }
  .markdown :global(hr) { margin: 1.6em 0; border-color: var(--color-line); }

  .markdown :global(code) {
    border-radius: 2px;
    background: var(--color-surface-sunken);
    padding: 0.1em 0.35em;
    font-family: ui-monospace, monospace;
    font-size: 0.9em;
  }

  .markdown :global(pre) {
    overflow-x: auto;
    border-radius: 4px;
    background: var(--color-surface-sunken);
    padding: 0.9em 1.1em;
  }

  .markdown :global(pre code) {
    background: none;
    padding: 0;
  }

  .markdown :global(blockquote) {
    border-left: 3px solid var(--color-line);
    padding-left: 1em;
    color: var(--color-ink-muted);
  }

  .markdown :global(:is(th, td)) {
    border: 1px solid var(--color-line);
    padding: 0.35em 0.7em;
  }
</style>
