# Contributing

**English** · [简体中文](CONTRIBUTING.zh-CN.md)

Request new icons and effects through an [issue](https://github.com/zerx-lab/zerx-icons/issues/new/choose). You describe what you need; a bot draws, reviews and merges it.

## Making a request

Use the matching form, one icon or effect per issue. These points are checked automatically, and all of them must hold:

- The **name** is kebab-case, starts with a letter, has at most 40 characters, and is not used by an existing icon, an alias or a queued request. It describes the shape, not the use: `trash`, not `delete`.
- Each **description** has 10–600 characters. For an icon, give the shape and the usage; for an effect, the look, the motion and the usage.
- All three **confirmations** are ticked.
- You have at most 3 requests queued.

Otherwise the issue gets the `needs-info` label and a list of what is missing. Edit the issue and save it to run the check again. It closes after 14 days without an update.

## What is not accepted

- Brand or product logos, and shapes traced from someone else's work.
- A meaning that an existing icon already covers. File a bug instead and suggest a search tag for that icon.
- Shapes with text or photos, or that cannot be read at 16px.
- Anything that breaks the [design guide](docs/icon-design.md) (in Chinese), such as custom colors, stroke widths or canvas sizes.
- Sexual, hateful or illegal content.

When the bot decides that a request cannot be done, it gives the reason, adds the `declined` label and closes the issue. Reopen it if you have more to add.

## What happens next

| Label | Meaning |
|---|---|
| `needs-info` | Something is missing; edit the issue |
| `accepted` | Queued, built in order of submission |
| `declined` | Will not be done; see the comment |
| `no-auto` | Handled by a maintainer, not by the bot |

A linked pull request appears once the work is done. It merges after the design checks, three CI jobs and a visual review. The issue then closes and the website updates.

## Sending a pull request

Welcome; a maintainer reviews and merges it. Edit only `icons/<name>/`, then run:

```sh
bun install
bun run build
bun run readme
bun run check
```

Read the [icon design guide](docs/icon-design.md) before drawing. Open an issue before changing the compiler or an adapter package.
