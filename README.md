# HN jobs parser

Installation:

1. Download the `.deb` from the latest release and install it:

```sh
$ sudo apt install ./hnparser_*_amd64.deb
```

2. Configure `/etc/hnparser/env` (see `.env.example`) and start the service:

```sh
$ sudo install -D -m 600 .env.example /etc/hnparser/env
$ sudo systemctl start hnparser
```

The service is enabled on install and restarted on upgrade. It does not start until `/etc/hnparser/env` exists.

To view logs:

```sh
$ journalctl -u hnparser
```
