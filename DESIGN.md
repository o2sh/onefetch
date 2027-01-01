# Architecture

Onefetch reads a Git repository, collects information about it, and prints that
information next to the logo of the repository's main language (or as JSON/YAML).

The boxes are the layers, and the arrows are what goes in and out of them:

```
command line
config file                     repository                     ascii art
     │                              │                              │
     ▼                              ▼                              ▼
┌─────────┐   what to collect   ┌────────┐       fields        ┌────────┐
│ options │ ──────────────────► │  data  │ ──────────────────► │ render │ ──► stdout
└─────────┘                     └────────┘                     └────────┘
     │                                                             ▲
     └───────────────────── how to display it ─────────────────────┘
```

- `options` : Merges the command line and the config file into `InfoOptions` and `RenderOptions`.
- `data` : Collects the information about the repository into an `Info`.
- `render` : Prints an `Info`: beside the ascii art or an image, or as JSON/YAML.

`language` holds the supported languages and their ascii art. It is shared by `data`
and `render`.

`data` is the backend: it reads the repository and turns what it finds into an
`Info`. `render` is the frontend: its only job is to display that `Info`.

## Fields

What `data` hands to `render` is an `Info`: a title, a list of fields and the main
language. The boxes are what a field becomes on its way to the output:

```
               ┌───────┐     ┌──────────────────┐     ┌──────────────┐     ┌────────────┐
repository ──► │ Field │ ──► │    FieldView     │ ──► │     Line     │ ──► │  Segment   │ ──► stdout
               └───────┘     ├──────────────────┤     ├──────────────┤     ├────────────┤
                             │ key: String      │     │ Vec<Segment> │     │ text       │
                             │ value: Vec<Line> │     └──────────────┘     │ color      │
                             └──────────────────┘                          │ background │
                                                                           │ bold       │
                                                                           └────────────┘
```

- `Field` : One piece of information about the repository. It is plain data: no
  formatting and no colors. It is all that `render` gets from `data` for a field.
- `FieldView` : The same field, seen as something to display: a key, and a value
  as lines.
- `Line` : One line of output, made of `Segment`s.
- `Segment` : A piece of text with its own style. The text is sanitized when it is
  printed, since text from the repository can contain control characters.

## Options

The boxes are what each layer gets from the command line and the config file:

```
                                  ┌───────────────┐
command line ──┐              ┌─► │  InfoOptions  │ ──► data
               │              │   └───────────────┘
               ├──► options ──┤
               │              │   ┌───────────────┐
config file ───┘              └─► │ RenderOptions │ ──► render
                                  └───────────────┘
```

- `InfoOptions`, read by `data`: what to collect, such as which fields, how
  many entries to keep and what to leave out. A flag that changes the content of
  the JSON/YAML output belongs here.
- `RenderOptions`, read by `render`: how to print it, such as the output
  format, the ascii art or image, the colors and how values are formatted.

## Languages

At build time, `build.rs` generates the `Language` enum:

```
languages.yaml ──┐
                 ├──► build.rs ──► Language
language.tera ───┘
```
