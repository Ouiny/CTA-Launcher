# Page tests

The launcher's page (`../ui/dash.html`) run in Node against a stubbed document: no window, no engine, no game.

```
node tests-page/run.js
```

`extract.js` writes the page's script to `dash_script.js` (not committed); every `*_test.js` then loads it and ends with `NO PROBLEMS` or the list of what failed. `kb_real.json` and `city/kc_real.json` are the host's answers for default key files.
