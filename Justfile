service := "io.github.tulilirockz.BootcDbusProxy"
object := "/io/github/tulilirockz/BootcDbusProxy"
interface := "io.github.tulilirockz.BootcDbusProxy"

call-method *ARGS:
    busctl call {{ service }} {{ object }} {{ interface }} {{ ARGS }}

privileged-run:
    cargo build
    sudo ./target/debug/bootcd-proxy

policy:
    install -Dpm0644 -t /etc/dbus-1/system.d/ ./bootcd-proxy.conf
