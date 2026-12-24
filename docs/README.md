# Documentation

## Writing JSDoc

Use following tags to create robust references using JSDoc.

- `@category` : Specifies the category in which the reference documentation will be placed. You can use `/` to specify depth (e.g. `Repository/Methods`).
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

# Generate all korean reference docuementations.
just docs-gen reference --lang=ko

# Generate specific reference documentations with glob pattern.
just docs-gen reference --pattern='Tree/Methods/*'

# Translate with OpenAI. Or pass api token with environment variables. (/docs/.env)
just docs-gen reference --translate-ai-token="<OpenAI API Key>"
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
