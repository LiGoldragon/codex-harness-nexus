# Upgrades

## 0.6.2

The Codex Harness Nexus moves onto ethos-zero 36 and the train: Flow 58d9a7a, harness-nexus-library 0.3.1, signal-codex-harness-nexus 0.7.0 and meta-signal-codex-harness-nexus 0.6.0.

operation.ethos is a Library and memory.ethos a Matrix. They generate the same names, and the store is unchanged: the tests open a 0.6.1 store and read it back the same.

The lane failure is renamed Unobserved.

The text budget is kept and answered by the Nexus: a valid one is stored and shown in the configuration readout, and an invalid one is refused as before. It bounds no parsing until the ruling xw0p is built.

Report authority is unchanged: only the paired translator reports. A direct caller on the public socket is refused as before, and is now told why: it is answered `ReportRefused(UnboundPeer)`, from signal-codex-harness-nexus 0.7.0, where 0.6.1 dropped its connection unanswered.

The meta socket is the train's: it now admits any peer able to open it, where before only the paired translator was admitted. This stays until the ruling xw0p is built. The socket file itself is not owner-only: codex-harness-meta.sock is created at 0755 under the usual umask, and only its place directory, at 0700, keeps other users out.

A boundary, not mended here: the shared translator's public socket admits any peer able to open it, and an emission names the executable the translator runs (gws4). The mend, which takes emissions from the paired Nexus alone, lands with translator d827. Until then this version is not deployed.
