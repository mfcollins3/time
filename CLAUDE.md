# Claude Code Instructions

This document contains instructions for Claude Code to use when performing tasks
or generating source code.

## About Naked Time

The name of the product is Naked Time. Naked Time is a time management product
that helps users to plan their day and track time spent working on important
activities. Naked Time is based around the
[Pomodoro Technique](https://en.wikipedia.org/wiki/Pomodoro_Technique).

## Source code file headers

All source files (e.g. program files that can have comments) should include the
standard comment in the file header:

```plain
Copyright 2026 Michael F. Collins, III
Licensed under the Naked Time license. See LICENSE.md for details.
```

This comment block should be at the top of source files. Source files such as
shell scripts that have shebang headers can place the shebang header above the
standard file header comment block.

The standard file header comment is not necessary in documentation files such as
Markdown or HTML documents.

## .gitattributes

Any files with new extensions should be added to the `.gitattributes` file to
indicate whether the file is text or binary, and if text, what line endings
should be used when the file is committed to the Git repository. Singular files
such as dotfiles (e.g. `.gitignore` or `Dockerfile`) should have their filename
included in the `.gitattributes` file.

## Architectural decision records (ADRs)

Any significant architectural decision records should be captured as an
Architectural Decision Record using the `software-architecture:adr` skill. ADRs
should be located in the `docs/adrs` subdirectory.

## Test-driven development

Use test-driven development techniques when writing source code. Create unit
tests for all source code written when possible. Do not write code that cannot
be unit tested, such as error conditions. Unit tests should cover all possible
cases and outcomes, including testing panics. Collaborate with the human
developer if there is code that is difficult to test.

## Product documentation

Product documentation is stored in the `website` subdirectory. The website is
an [Astro](https://astro.build) website using the
[Starlight](https://astro.build/themes/details/starlight/) theme. The
documentation should be updated when adding, changing, or removing features or
functionality in the products.
