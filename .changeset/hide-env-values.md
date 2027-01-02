---
"@omnidotdev/eden-cli": patch
---

`eden check` no longer prints any part of an environment variable's value, only whether it is set. Values such as API keys could show up in CI logs before this change.
