# AGENTS.md

## Language

- Write tickets (title, description, notes) in Vietnamese.
- Write pull requests (title and description) in Vietnamese.

## Reference source

- `original-jxonline-minhphung/` is the original JX Online C++ source. Use it as a read-only reference for original behavior, UI layouts and data formats.
- Game behavior must follow the original logic. Read the original implementation before you write or change a behavior.
- Many of its files use GBK encoding. Read them with `iconv -f GBK -t UTF-8 -c <file>`.
