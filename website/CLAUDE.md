# Claude Code Instructions

This directory contains the product documentation website for Naked Time. The
documentation website is created using [Astro](https://astro.build) with the
[Starlight](https://astro.build/themes/details/starlight/) theme. The product
documentation is built and published to GitHub Pages for hosting at
<https://mfcollins3.github.io/time/>.

See `docs/adrs/draft-publish-docs-with-astro-starlight.md` for why the site is
built this way.

## Building and previewing

Use pnpm, not npm or yarn. Run these from `website`:

```sh
pnpm install --frozen-lockfile
pnpm dev        # serve the site locally and reload on changes
pnpm build      # build the site into dist/
pnpm preview    # serve the built site from dist/
```

`pnpm build` must pass before committing. The website has no test suite, so the
build and a look at the changed pages are the checks.

When changing a dependency, run `pnpm install` without `--frozen-lockfile` and
commit `pnpm-lock.yaml` with `package.json`.

Local development uses the Node.js version in `.node-version`. CI sets its own
version in `.github/workflows/docs.yml`, so do not rely on features that only
the newer of the two supports.

## Adding or changing a page

Pages are in `src/content/docs/`, and the file path determines the URL:

* `getting-started/` is for installing Naked Time and using it for the first
  time.
* `guides/` is for concepts and for how to do specific tasks. Document new
  command line commands here, not in `getting-started/installation.md`.

Start every page with `title` and `description` frontmatter. Set
`sidebar.order` when the position in the sidebar matters:

```yaml
---
title: Installation
description: Install Naked Time on macOS, Linux, or Windows.
sidebar:
  order: 2
---
```

Pages in these two directories appear in the sidebar automatically. A new
directory needs its own entry in `sidebar` in `astro.config.mjs`.

Use `.md` unless the page needs a component; then use `.mdx` and import the
component from `@astrojs/starlight/components`, as `index.mdx` does. Pages do
not need the license header, but `.mjs` and `.ts` files do.

## Links

The site is served under `/time` (`base` in `astro.config.mjs`), and Astro does
not add that prefix to links in page content or frontmatter. Start internal
links with `/time/` and end them with `/`:

```md
[Install Naked Time](/time/getting-started/installation/)
```

The build does not report broken internal links. Check new links with
`pnpm preview`, and when moving or renaming a page, search `src` for links to
its old URL.

## Writing style

* Write for people who use Naked Time, not for its developers. Address the
  reader as "you".
* Use sentence case for headings, and do not repeat the page title as a
  heading.
* Capitalize "Pomodoro" and "Naked Time". The command is `naked-time`.
* Use `sh` for command blocks, without a `$` prompt.
* Wrap prose at about 80 columns.

## Keeping the documentation accurate

* Document only what the products do today, not planned features.
* Check commands, options, and defaults against the source in `src/cli` or the
  output of `cargo run -- <command> --help`, run from `src/cli`.
* Do not run commands that add, change, or delete Pomodoros to produce
  examples. They use the real database at `$HOME/.naked-time/data.db`.
* The root `README.md` repeats the installation steps. Update it along with
  `getting-started/installation.md`.

## Publishing

`.github/workflows/docs.yml` builds the site on pull requests that change
`website`, and builds and deploys it on pushes to `main`. Merging a change
publishes it, even if the feature it describes has not been released.

The website is not versioned or released by release-please. Use the `docs`
Conventional Commits type for changes that only affect the website.

## Directory layout

```plain
website/                      Directory containing the documentation website
|-- public/                   Files served as they are, such as favicon.svg
|-- src/
|   |-- content/
|   |   |-- docs/
|   |   |   |-- getting-started/  Installation and introduction pages
|   |   |   |-- guides/           Concept and task pages
|   |   |   |-- index.mdx         Landing page
|   |-- content.config.ts     Content collection definition
|-- .node-version             Node.js version for local development
|-- astro.config.mjs          Site URL, base path, sidebar, and Starlight options
|-- package.json              Scripts, dependencies, and the pinned pnpm version
|-- pnpm-lock.yaml            Locked dependency versions
```

`dist/`, `.astro/`, and `node_modules/` are generated and are not committed.
