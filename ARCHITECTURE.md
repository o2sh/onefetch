# Architecture

Onefetch reads a Git repository, collects information about it, and prints that
information next to the logo of the repository's main language (or as JSON/YAML).

At build time, `build.rs` generates the `Language` enum:

```
languages.yaml ──────────────┐
                             ├──► build.rs ──► $OUT_DIR/language.rs ──► language::Language
src/language/language.tera ──┘    (tera)
```

At run time:

```
command line ──► cli ─────┐
                          ├──► options ──┬── InfoOptions ───► data ──► Info ──┐
config file ──► config ───┘              │                                    ▼
                                         └── RenderOptions ───────────────► render ──► stdout
```

## Domains

| Domain     | Role                                                                                |
| ---------- | ----------------------------------------------------------------------------------- |
| `options`  | Merges the command line and the config file into `InfoOptions` and `RenderOptions`. |
| `data`     | Collects the information about the repository into an `Info`.                       |
| `render`   | Prints an `Info`: beside the ascii art or an image, or as JSON/YAML.                |
| `language` | The supported languages, shared by `data` and `render`.                             |

`data` and `render` are a backend and a frontend. `data` fetches the
information from the repository and normalizes it into an `Info`, which is its
API. `render` only displays that `Info` to the user, in a pleasing way.

### Dependencies

- Dependencies follow the diagram, left to right: a domain never uses one that
  comes after it. In particular, `data` must not depend on `render`.
- `data` and `render` only meet through `Info`: `data` never formats or colors
  anything, and `render` never reads the repository.
- `data` and `render` never see the command line or the config file, only
  their own options struct.

Everything is one crate, so the compiler doesn't enforce these rules; check
them when reviewing imports.

## Options

`options` merges the command line and the config file (the argument, else the
config, else a default) and splits the result in two:

- `InfoOptions`, read by `data`: what to collect, such as which fields, how
  many entries to keep and what to leave out. A flag that changes the JSON/YAML
  output belongs here.
- `RenderOptions`, read by `render`: how to print it, such as the output
  format, the ascii art or image, the colors and how values are formatted.

## Collecting data (`data`)

`build_info` returns an `Info`: a title and a list of fields, one plain data
struct per field in `data/fields/`.

It works in two steps:

1. `build_info` computes the expensive inputs once, shared by all fields: the
   commit history (a single traversal, in `data/git/`), the lines of code per
   language (in parallel), the package manifest and the latest tag.
2. `InfoBuilder` (`data/builder.rs`) builds each enabled field from those
   inputs, in the order `build_info` calls it.

A field is plain data: no formatting and no colors. It is serialized as is for
`-o`, so its JSON/YAML shape is a public format.

## Displaying data (`render`)

`render::Printer` prints an `Info`: the ascii art (or an image) on the left,
the info lines on the right.

`render/fields/` mirrors `data/fields/`: each field implements `FieldView`,
which gives its key and its value lines. A line is made of text segments that
each name a `Style` (key, value, title...). Only `colors.rs` turns a `Style`
into a color, from the language and the color options, and only `printer.rs`
writes the result to the terminal.

> [!IMPORTANT]
> Text from the repository (author names, file names, the description...) can
> contain control characters. `printer.rs` runs `sanitize` on everything it
> prints; never write to the terminal from anywhere else.

## Tests

- **Unit tests** sit next to the code, in a `#[cfg(test)] mod tests` at the
  bottom of each module.
- **Integration tests** in `tests/` run `build_info` on real repositories,
  built by the shell scripts in `tests/fixtures/`, and compare the output with
  `insta` snapshots. After an intended change to the output, accept the new
  snapshots with `cargo insta review`.
- **Benchmarks** in `benches/` time `build_info` (criterion, `cargo bench`).

`lib.rs` exists only so that `tests/` and `benches/` can reach the modules; it
is not a stable API.
