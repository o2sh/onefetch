<script lang="ts">
  import toast from 'svelte-hot-french-toast';
  import type { LanguageColors } from '../../../languages.yaml';

  let {
    name,
    ascii,
    colors,
    icon
  }: { name: string; ascii: string; colors: LanguageColors; icon: string } =
    $props();

  let dark = $state(true);
  let trueColor = $derived(colors.hex != null);

  const colorAt = (i: number) => {
    if (trueColor && colors.hex) return colors.hex[i];
    return colors.ansi[i] === 'white' && !dark ? 'black' : colors.ansi[i];
  };

  // Each {n} token closes the previous span and opens one in color n.
  let html = $derived(
    ascii
      .split('\n')
      .map(
        (line) =>
          `<span>${line.replace(
            /\{(\d+)\}/g,
            (_match, i) =>
              `</span><span style="font-weight: bold; color: ${colorAt(Number(i))}">`
          )}</span>`
      )
      .join('\n')
  );

  async function copy() {
    try {
      await navigator.clipboard.writeText(ascii.replace(/\{\d+\}/g, ''));
      toast.success('Copied to clipboard');
    } catch {
      toast.error('Could not copy to clipboard');
    }
  }
</script>

<div class="language-name">
  <h3 class="nerd-font" style:color={colors.chip}>{icon}</h3>
  <h3 id={name}><a href="#{name}">{name}</a></h3>
</div>

<div class={['logo-container', { dark }]}>
  <!-- eslint-disable-next-line svelte/no-at-html-tags -->
  <pre>{@html html}</pre>
</div>

<div class="controls">
  <div class="checkboxes">
    <label><input type="checkbox" bind:checked={dark} /> Dark</label>
    <label>
      <input
        type="checkbox"
        disabled={colors.hex == null}
        bind:checked={trueColor} />
      True Color
    </label>
  </div>
  <button
    type="button"
    onclick={copy}
    aria-label="Copy {name} ASCII to clipboard">
    Copy
  </button>
</div>

<style>
  .logo-container {
    display: flex;
    justify-content: center;
    background-color: white;
  }

  .logo-container.dark {
    background-color: black;
  }

  pre {
    line-height: 1.1;
    background-color: inherit;
    display: inline-block;
    margin-bottom: 0;
  }

  .language-name {
    display: flex;
    align-items: baseline;
    gap: 0.5rem;
  }

  .checkboxes {
    display: flex;
    gap: 1rem;
  }

  .controls {
    margin-top: 0.5rem;
    display: flex;
    justify-content: space-between;
    align-items: baseline;
  }
</style>
