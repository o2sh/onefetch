<script lang="ts">
  import { onMount } from 'svelte';
  import { Toaster } from 'svelte-hot-french-toast';
  import data from '../../../languages.yaml';
  import AsciiPreview from './AsciiPreview.svelte';
  import '../app.css';

  const languages = Object.entries(data).map(([name, language]) => ({
    name,
    ...language,
    icon: language.icon
      ? String.fromCodePoint(parseInt(language.icon.slice(3, -1), 16))
      : '\u{25CF}'
  }));

  const languageTypes = [...new Set(languages.map(({ type }) => type))];

  let selectedTypes = $state([...languageTypes]);
  let filteredLanguages = $derived(
    languages.filter(({ type }) => selectedTypes.includes(type))
  );

  let release: { tag_name: string; html_url: string } | undefined = $state();

  onMount(async () => {
    const response = await fetch(
      'https://api.github.com/repos/o2sh/onefetch/releases/latest'
    );
    if (response.ok) release = await response.json();
  });
</script>

<Toaster position="bottom-center" />

<header>
  {#if release}
    <div class="banner">
      Onefetch {release.tag_name} is here 🎉
      <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
      <a href={release.html_url}>Learn More</a>📝
    </div>
  {/if}
  <h1>Onefetch</h1>
  <p>
    <small>
      <a href="https://github.com/o2sh/onefetch">github</a> |
      <a href="https://github.com/o2sh/onefetch/wiki">wiki</a>
      | built with ❤ by
      <a href="https://github.com/spenserblack">@spenserblack</a> and
      <a href="https://github.com/o2sh">@o2sh</a>
    </small>
  </p>
</header>
<main>
  <p>
    This page displays an ASCII preview for all the programming languages
    supported by onefetch. Like the binary, the data is sourced from the <a
      href="https://raw.githubusercontent.com/o2sh/onefetch/main/languages.yaml">
      <code>Languages.yaml</code>
    </a> file, and the layout aims to replicate how the logo would appear inside a
    terminal.
  </p>
  <p>
    Suggestions and PRs are welcome at <a
      href="https://github.com/o2sh/onefetch">
      github.com/o2sh/onefetch
    </a>
  </p>

  <details>
    <summary>
      <h3>Languages <small>({filteredLanguages.length})</small></h3>
      <span class="button">Filter by type</span>
    </summary>
    <div class="checkbox-group">
      {#each languageTypes as type (type)}
        <label>
          <input type="checkbox" value={type} bind:group={selectedTypes} />
          {type}
        </label>
      {/each}
    </div>
    <small>
      Note: By default, onefetch will only recognize <strong>
        programming
      </strong>
      and <strong>markup</strong> types. Use the
      <code>--language-types</code> flag to configure.
    </small>
  </details>

  {#each filteredLanguages as language (language.name)}
    <AsciiPreview
      name={language.name}
      ascii={language.ascii}
      colors={language.colors}
      icon={language.icon} />
  {/each}
</main>

<style>
  .banner {
    background-color: black;
    position: absolute;
    top: 0;
    left: 0;
    width: 100%;
    text-align: center;
    padding: 1rem 0;
    color: white;
  }

  summary {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-top: 3rem;
    margin-bottom: 1.5rem;
    cursor: pointer;
    list-style: none;
  }

  summary::-webkit-details-marker {
    display: none;
  }

  summary h3 {
    margin: 0;
  }

  .checkbox-group {
    margin-top: 1.5rem;
  }

  .checkbox-group label {
    width: fit-content;
    text-transform: capitalize;
  }
</style>
