# CR_2_DIFF_REQUEST_LOG

identity: `platform::PLATFORM_LEDGER_LOCAL_UNSIGNED` · template `platform::PLATFORM_LEDGER_TEMPLATE_V2` · cr 2
predecessor: `a33083695c3a743511954d963168622ac9e1365265d4d389572386cbca9a8923` · baseline `652422c1085d72b818a384164db605b060256c1d24a825040ea58c6ac5bd4fb3`

#### C13-1 · Does the platform keep a request log for a domain that asks for one?
`one` · seeds `PBST` · requires C3-1 · traces SM-7a, `6c` §5
options: yes · no
```yaml
yes
```

#### C13-2 · How does a log entry commit?
`one` · seeds `PBST` · requires C13-1, C3-3 · traces SM-7a, D8
options: with the run's changes, in one transaction · on its own
```yaml
"with the run's changes, in one transaction"
```
