# CR_2_DIFF_REQUEST_LOG

identity: `platform::PLATFORM_LEDGER_SIGNED_FEDERATED` · template `platform::PLATFORM_LEDGER_TEMPLATE_V2` · cr 2
predecessor: `11f04888402079e3196f39ff4818ba98372c379390e6e8acde67ee8c4524aebe` · baseline `none`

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
