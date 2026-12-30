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
  let query = $state('');
  let showFilters = $state(false);

  let filteredLanguages = $derived(
    languages.filter(
      ({ name, type }) =>
        selectedTypes.includes(type) &&
        name.toLowerCase().includes(query.trim().toLowerCase())
    )
  );

  let release: { tag_name: string; html_url: string } | undefined = $state();

  onMount(async () => {
    const response = await fetch(
      'https://api.github.com/repos/o2sh/onefetch/releases/latest'
    );
    if (response.ok) release = await response.json();
  });
</script>

<svelte:head>
  <title>Onefetch</title>
  <meta
    name="description"
    content="Every language supported by onefetch, rendered as it appears in a terminal." />
</svelte:head>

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
</header>
<main>
  <p>
    Every language supported by onefetch, rendered as it appears in a terminal.
    Data sourced from <a
      href="https://raw.githubusercontent.com/o2sh/onefetch/main/languages.yaml">
      <code>Languages.yaml</code>
    </a>.
  </p>
  <p>
    Suggestions and PRs are welcome at <a
      href="https://github.com/o2sh/onefetch">
      github.com/o2sh/onefetch
    </a>
  </p>

  <h3>Languages <small>({filteredLanguages.length})</small></h3>

  <div class="toolbar">
    <input
      type="search"
      placeholder="Search languages"
      aria-label="Search languages"
      bind:value={query} />
    <button
      type="button"
      aria-expanded={showFilters}
      aria-controls="type-filter"
      onclick={() => (showFilters = !showFilters)}>
      Filter by type
    </button>
  </div>

  {#if showFilters}
    <div id="type-filter">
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
    </div>
  {/if}

  {#each filteredLanguages as language (language.name)}
    <AsciiPreview
      name={language.name}
      ascii={language.ascii}
      colors={language.colors}
      icon={language.icon} />
  {:else}
    <p class="empty">No languages match your search.</p>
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

  .toolbar {
    display: flex;
    gap: 1rem;
    margin-bottom: 1.5rem;
  }

  .toolbar input,
  .toolbar button {
    font: inherit;
  }

  .toolbar input {
    flex: 1;
    min-width: 0;
    margin: 0;
    /* iOS Safari zooms into inputs below 16px on focus. */
    font-size: max(16px, 1em);
  }

  #type-filter {
    margin-bottom: 1.5rem;
  }

  .empty {
    text-align: center;
    margin-top: 3rem;
  }

  .checkbox-group label {
    width: fit-content;
    text-transform: capitalize;
  }
</style>
