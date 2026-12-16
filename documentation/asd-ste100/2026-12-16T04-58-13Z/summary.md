# ASD-STE100 check, 2026-12-16T04:58:13Z

## Scope

The English procedural documents, as the ASD-STE100 skill defines them:

- `QUICKSTART.md`
- `documentation/Administrator_Guide.md`
- `documentation/Troubleshooting_Guide.md`
- `documentation/User_Guide.md`

Translations, `CHANGELOG.md`, the README files and the copied Linux and
operations guides are out of scope.

## Run

- Checker: `ste` 1.2.0 (ASD-STE100 Issue 9 dictionary), through
  `validate_asd_ste100.sh` with `--config documentation/asd-ste100/ste.yaml`.
- Exit code: 1 (findings).
- Reports: `ste.txt`, `ste.json` and `ste.sarif` in this folder.

## Result

Result state: **FAIL**.

| File                                     | Errors | Warnings |
| ---------------------------------------- | -----: | -------: |
| `QUICKSTART.md`                          |     40 |      179 |
| `documentation/Administrator_Guide.md`   |    143 |      750 |
| `documentation/Troubleshooting_Guide.md` |    268 |    1,191 |
| `documentation/User_Guide.md`            |    141 |      665 |
| **Total**                                |    592 |    2,785 |

Errors by rule:

| Rule              | Errors | Notes                                                     |
| ----------------- | -----: | --------------------------------------------------------- |
| `approved-words`  |    581 | Mostly technical vocabulary outside the dictionary        |
| `sentence-length` |     10 | 6 of them are link lists in References or link sections   |
| `modal-verb`      |      1 | "could" in a cause statement of the Troubleshooting Guide |

Most warnings are `approved-words` (2,033) and `approved-form` (350).

## Compliance label

**Readable.** The procedures are written in clear technical English with the STE
structure (one instruction per step, imperative, short sentences), but the
findings above are not resolved and are not recorded as exceptions in
`terminology.md`. `STE-pragmatic` and `STE-strict-reviewed` do not apply.

## Next steps

1. Add the project's recurring technical vocabulary to `ste.yaml` or record it
   as exceptions in `terminology.md`.
2. Rewrite the four prose sentences over the limit and the "could" sentence.
3. Exclude link lists (References sections) from the sentence-length rule, or
   accept them as recorded exceptions.
4. Run the checker again into a new folder.
