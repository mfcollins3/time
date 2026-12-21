# Contributing to Naked Time

Thank you for taking an interest in Naked Time. Please read these guidelines
before you open an issue or a pull request, because Naked Time accepts some
kinds of contributions and not others.

1. [Source-available, not open source](#source-available-not-open-source)
1. [What I accept](#what-i-accept)
1. [Why I can't accept new features](#why-i-cant-accept-new-features)
1. [Suggesting features](#suggesting-features)
1. [Submitting a bug fix](#submitting-a-bug-fix)
1. [Commit messages](#commit-messages)
1. [Questions](#questions)

## Source-available, not open source

Naked Time is a proprietary, commercial product. Its source code is available
so that you can learn from it, use and modify it for your own or your company's
internal use, and build integrations and extensions for it. It is not a free or
open source project, and having access to the source code does not give you the
rights that an open source license would.

The [Naked Time license](../LICENSE.md) sets the terms, and its
[FAQ](../LICENSE.md#faq) explains them in plain language. If anything in this
document conflicts with the license, the license applies.

## What I accept

| Contribution | Accepted? |
|---|---|
| Bug fixes | Yes. Keep them small and focused, with tests. |
| Documentation corrections, such as typos and wrong information | Yes. |
| New features and enhancements | No. |
| Large refactorings and redesigns | No. |

Pull requests that add features will be closed, and I will not review the code
in them. Please don't spend your time writing one.

## Why I can't accept new features

I plan to sell Naked Time commercially
([section 4 of the license](../LICENSE.md#4-future-commercial-license-requirement)).
To do that, the copyright and ownership of the product need to be clear.

A new feature adds new creative work and changes the direction of the product.
Taking that work from customers or other people raises questions about who
wrote it and who owns it. There are legal discussions about copyright and
ownership that prevent me from accepting new features, even though
[section 5](../LICENSE.md#5-contributions) of the license covers
contributions. A bug fix is different: it is narrow, and it corrects behavior
that the product is already meant to have.

This is not a judgment about the quality of your work or your ideas.

## Suggesting features

I would still like to hear what you need. Start a conversation in
[GitHub Discussions](https://github.com/mfcollins3/time/discussions) and
describe the problem that you want Naked Time to solve. Please don't include
code.

You can also build your own integration or extension. Original integrations and
extensions are your own products; see
[question 4 of the license FAQ](../LICENSE.md#4-if-i-create-an-extension-or-integration-for-your-product-can-i-charge-for-its-use)
for what that means.

## Submitting a bug fix

1. Search the [issues](https://github.com/mfcollins3/time/issues) for the bug.
   If it isn't there, open a bug report before you start on the fix.
1. Fork the repository and create a branch for your fix.
1. Write a test that fails because of the bug, and then make it pass.
1. Change only what the fix needs.
1. Start any new source file with the standard header:

   ```plain
   Copyright 2026 Michael F. Collins, III
   Licensed under the Naked Time license. See LICENSE.md for details.
   ```

1. Update the documentation in `website/` if the fix changes behavior that it
   describes.
1. Write your commit messages as described below.
1. Open a pull request that links to the issue. In the pull request template,
   check the box that says you agree that your contribution is made under
   [section 5 of the license](../LICENSE.md#5-contributions). I can't merge a
   pull request without it.

## Commit messages

Commit messages follow
[Conventional Commits](https://www.conventionalcommits.org/):

```plain
type(scope): summary
```

The types used in this repository are `feat`, `fix`, `docs`, `refactor`,
`build`, `ci`, and `chore`. A bug fix uses `fix`, and a documentation
correction uses `docs`.

### Scopes

| Scope | Use it for | Code |
|---|---|---|
| `cli` | The command line application and its MCP server | `src/cli` |
| `ios` | The iPhone and iPad application | `src/apple` |
| `watchos` | The Apple Watch application | `src/apple` |

Leave the scope off when a change is not specific to one of these, such as a
change to the CI workflows or to the documentation website.

The release tooling,
[release-please](https://github.com/googleapis/release-please), reads commit
messages to choose version numbers and write changelogs. Don't use the
`chore(main)` scope, which is reserved for release pull requests. Mark a
breaking change with `!` after the scope or with a `BREAKING CHANGE:` footer.

Examples:

```plain
fix(cli): keep the end time when updating a Pomodoro
fix(ios): restore the timer after the app restarts
fix(watchos): play the alarm when the wrist is lowered
docs: correct the Homebrew install command
```

## Questions

Ask in [GitHub Discussions](https://github.com/mfcollins3/time/discussions).
