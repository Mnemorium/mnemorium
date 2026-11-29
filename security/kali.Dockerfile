# Kali toolset for the manual phases of a Mnemorium pentest.
#
# Built once by `script/pentest_kali.sh`, then reused for every run. The image
# carries only tools the skill's catalog actually names; the automated scanners
# (Schemathesis, ZAP, Semgrep) live in CI and are deliberately absent.
#
# `--network host` is the caller's job, so `127.0.0.1:4080` resolves to the
# disposable instance the skill booted.
#
# Kali is a rolling distribution: the tag tracks a moving base and a digest
# would go stale within days. Both DL3006 and DL3008 are ignored for that reason.
# hadolint ignore=DL3006
FROM kalilinux/kali-rolling

ENV DEBIAN_FRONTEND=noninteractive

# hadolint ignore=DL3008
RUN apt-get update \
	&& apt-get install --no-install-recommends --yes \
	curl \
	ffuf \
	jq \
	netcat-traditional \
	nikto \
	nmap \
	nuclei \
	openssl \
	sqlmap \
	testssl.sh \
	whatweb \
	&& rm -rf /var/lib/apt/lists/*

WORKDIR /out

CMD ["bash"]
