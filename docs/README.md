# Documentation

## Writing JSDoc

Use following tags to create robust references using JSDoc.

- `@category` : Puts the function or method in the reference. Methods go to the page of their class (`docs/reference/<Class>.md`). Functions go to the page named by the first part of the category (e.g. `Repository`).
- `@signature` : Describes what type of signature a function or method has. Please write a type declaration in the TypeScript language.
- `@param` : Write all parameters.
- `@returns` : Specifies what value is returned.
- `@throws` : Write documentation for errors that should be noted.
- `@example` : Examples are not required, but are recommended as they make the behavior easier to understand.

## Generating Reference

To automatically generate reference documentations after writing a JSDoc, please run the command below.

```shell
# Generate all reference documentations.
just docs-gen reference

# Update all korean reference documentations. Translated text is kept, and entries without a translation are added in english.
# Remove the "Not translated yet" comment of an entry when you translate it, or the next run replaces your text.
just docs-gen reference --lang=ko

# Generate specific reference documentations with glob pattern, matched against `<page>/<name>`.
just docs-gen reference --pattern='Tree/*'

# Translate with OpenAI. Or pass api token with environment variables. (/docs/.env)
# This replaces the existing translation of every entry that matches the pattern.
just docs-gen reference --lang=ko --pattern='Tree/walk' --translate --translate-ai-token="<OpenAI API Key>"
```

## Generating llms.txt

`llms.txt` (an index of the guides and every reference entry) and `llms-full.txt` (the guides and the full reference
in plain markdown) are generated from `index.d.ts` and the English guide pages at the end of every docs build, and
written to the build output. They are not committed. To look at them locally, run the command below; it writes both
files to `docs/public`, which is git-ignored for them.

```shell
just docs-gen llms

# Write the files to another directory.
just docs-gen llms --out-dir=/tmp/llms
```
