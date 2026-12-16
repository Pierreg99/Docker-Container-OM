# Masterclass DE – Grundlagen
1. Baue mit `cargo build --locked` und teste mit `cargo test --locked`.
2. `cargo run --locked -- probe` zeigt sichtbare Namespace-Handles, cgroup-Pfad und Controller. Dies ist kein Delegationsnachweis.
3. `cargo run --locked -- namespace-check` startet nur den fest definierten Diagnoseprozess. Exit 0: User- und UTS-Identität verändert, Elternprozess unverändert; Exit 77: Umgebung verweigert/unterstützt dies nicht; Exit 1: Fehler. Keine Container-Ausführung.
4. `cargo run --locked -- isolation-plan demo /rootfs/demo 134217728 64 /bin/echo hello` prüft nur einen Plan, ohne Dateisystemzugriff oder Mount.
5. `cargo run --locked -- run demo /bin/echo hello` muss fehlschlagen. Eine Rootfs-Zeichenfolge ist keine sichere Pfadauflösung. Nächste Lektionen: UID/GID-Mapping, Mount-Isolation, PID 1, cgroup-Delegation, Privilegienabwurf, OCI. Noch nicht implementiert.

## Wave 03
`cargo run --locked -- mapped-check` prüft ausschließlich einen fest definierten Kindprozess. Bei Exit 0 sind Einzel-ID-Mapping, Mount-/PID-Namespace, PID 1 und reduzierte Capability-Sätze nachgewiesen. Exit 77 ist keine Abnahme. Keine Mounts, kein Root-Wechsel, keine cgroup-Schreiboperationen. `cargo test --locked rootfs` prüft auf Linux x86_64 echte openat2-Pfadauflösung. Mount-Isolation und vollständige Privilegienabgabe bleiben offen.
