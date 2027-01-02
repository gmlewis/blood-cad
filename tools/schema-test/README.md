# `tools/schema-test`

Blood replacement for the sibling `scripts/schema-test` contract checker. It parses JSON with a
small dependency-free reader (`json.blood`), validates schema metadata (`$schema`, `$id`, `title`,
`description`, `required[0] == "schema"`, the `schema.const` tag prefix) and validates each
`schemas/<stem>.example.json` against `schemas/<stem>.schema.json` with support for `oneOf`,
`const`, `type`, `required`, `properties`, `additionalProperties`, `items`, `minItems`,
`maxItems`, `minimum`, and `enum`. It also runs negative checks (missing required key, wrong
schema tag, wrong string-property type, unexpected key) to prove the validator is not vacuous.

```sh
./scripts/schema-test                 # validates every schemas/*.schema.json
blood run tools/schema-test -- schemas/inspect.schema.json
```
