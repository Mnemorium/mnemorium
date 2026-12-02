#!/bin/bash
set -u -o pipefail

# Verify the numbered rules declared in TechnicalDesign.md.
#
# The scanner contract: a check never invokes ast-grep itself. It extracts
# through `scan_short <ID> <root> [--globs ...]` or `scan_json <ID> <root>
# [--globs ...]`, which share one batched `ast-grep scan` per distinct argument
# tuple (the root plus its globs) and slice the stream by rule id. So a new
# check adds a rule file and a registry line, not a scanner process. A SQL rule
# `sqlfluff` already enforces is not wrapped here; the remaining SQL checks read
# the migrations textually.

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
readonly SCRIPT_DIR
REPO_ROOT="$(cd -- "$SCRIPT_DIR/.." && pwd)"
readonly REPO_ROOT

readonly RULEBOOK="docs/development/TechnicalDesign.md"
# The security-event catalog is normative in the `logging` capability; OBS-006 parses it there (REQ-LOGGING-010).
readonly SECURITY_CATALOG="openspec/specs/logging/spec.md"
readonly CONFIG="rule_enforcer.yaml"
readonly SGCONFIG="sgconfig.yaml"

# Verbose mode: set by `-v`/`--verbose` with `check`; lists every check, pass or fail, instead of only the failures.
VERBOSE=0

# The whole configuration document as compact JSON, loaded once (see load_config); empty when the file is absent or empty.
CONFIG_JSON=""

# The batch workspace (`check` only) and the ast-grep `--filter` alternation shared by every batch.
ENFORCER_TMP=""
BATCH_FILTER=""

# --- Registry ---------------------------------------------------------------
#
# Every check is one line, `<ID>:<function>`, in declaration order. The function
# returns 0 when the rule holds and non-zero when it is violated; it may print a
# diagnostic on stdout, which the runner indents under the failure. The ID must
# name a row in the rulebook (see read_rulebook), and the function must be
# defined in this file.
#
# RULES=(
# 	"DOC-001:check_doc_001"
# )
RULES=(
	"DEPS-005:check_deps_005"
	"ARCH-001:check_arch_001"
	"ARCH-005:check_arch_005"
	"STY-RUST-001:check_sty_rust_001"
	"STY-RUST-002:check_sty_rust_002"
	"STY-RUST-003:check_sty_rust_003"
	"STY-RUST-004:check_sty_rust_004"
	"STY-RUST-005:check_sty_rust_005"
	"STY-RUST-006:check_sty_rust_006"
	"STY-RUST-007:check_sty_rust_007"
	"STY-RUST-008:check_sty_rust_008"
	"STY-RUST-009:check_sty_rust_009"
	"STY-RUST-010:check_sty_rust_010"
	"STY-RUST-011:check_sty_rust_011"
	"STY-RUST-012:check_sty_rust_012"
	"STY-RUST-013:check_sty_rust_013"
	"STY-RUST-017:check_sty_rust_017"
	"STY-RUST-014:check_sty_rust_014"
	"STY-RUST-015:check_sty_rust_015"
	"STY-RUST-016:check_sty_rust_016"
	"STY-RUST-018:check_sty_rust_018"
	"STY-RUST-021:check_sty_rust_021"
	"STY-RUST-020:check_sty_rust_020"
	"STY-RUST-064:check_sty_rust_064"
	"STY-RUST-022:check_sty_rust_022"
	"STY-RUST-023:check_sty_rust_023"
	"STY-RUST-024:check_sty_rust_024"
	"STY-RUST-025:check_sty_rust_025"
	"STY-RUST-026:check_sty_rust_026"
	"STY-RUST-027:check_sty_rust_027"
	"STY-RUST-028:check_sty_rust_028"
	"STY-RUST-029:check_sty_rust_029"
	"STY-RUST-030:check_sty_rust_030"
	"STY-RUST-031:check_sty_rust_031"
	"STY-RUST-032:check_sty_rust_032"
	"STY-RUST-033:check_sty_rust_033"
	"STY-RUST-034:check_sty_rust_034"
	"STY-RUST-036:check_sty_rust_036"
	"STY-RUST-037:check_sty_rust_037"
	"STY-RUST-039:check_sty_rust_039"
	"STY-RUST-040:check_sty_rust_040"
	"STY-RUST-041:check_sty_rust_041"
	"STY-RUST-042:check_sty_rust_042"
	"STY-RUST-043:check_sty_rust_043"
	"STY-RUST-044:check_sty_rust_044"
	"STY-RUST-045:check_sty_rust_045"
	"STY-RUST-046:check_sty_rust_046"
	"STY-RUST-047:check_sty_rust_047"
	"STY-RUST-048:check_sty_rust_048"
	"STY-RUST-049:check_sty_rust_049"
	"STY-RUST-050:check_sty_rust_050"
	"STY-RUST-051:check_sty_rust_051"
	"STY-RUST-052:check_sty_rust_052"
	"STY-RUST-053:check_sty_rust_053"
	"STY-RUST-054:check_sty_rust_054"
	"STY-RUST-055:check_sty_rust_055"
	"STY-RUST-056:check_sty_rust_056"
	"STY-RUST-057:check_sty_rust_057"
	"STY-RUST-058:check_sty_rust_058"
	"STY-RUST-059:check_sty_rust_059"
	"STY-RUST-060:check_sty_rust_060"
	"STY-RUST-061:check_sty_rust_061"
	"STY-RUST-062:check_sty_rust_062"
	"STY-RUST-063:check_sty_rust_063"
	"STY-RUST-065:check_sty_rust_065"
	"STY-RUST-066:check_sty_rust_066"
	"STY-RUST-067:check_sty_rust_067"
	"STY-RUST-068:check_sty_rust_068"
	"STY-RUST-069:check_sty_rust_069"
	"STY-RUST-070:check_sty_rust_070"
	"STY-RUST-071:check_sty_rust_071"
	"STY-RUST-072:check_sty_rust_072"
	"STY-RUST-073:check_sty_rust_073"
	"STY-RUST-074:check_sty_rust_074"
	"STY-RUST-075:check_sty_rust_075"
	"STY-RUST-076:check_sty_rust_076"
	"STY-RUST-077:check_sty_rust_077"
	"STY-RUST-078:check_sty_rust_078"
	"STY-RUST-079:check_sty_rust_079"
	"STY-RUST-080:check_sty_rust_080"
	"STY-RUST-081:check_sty_rust_081"
	"STY-RUST-082:check_sty_rust_082"
	"STY-RUST-083:check_sty_rust_083"
	"STY-RUST-084:check_sty_rust_084"
	"STY-RUST-085:check_sty_rust_085"
	"STY-RUST-086:check_sty_rust_086"
	"STY-RUST-087:check_sty_rust_087"
	"STY-RUST-088:check_sty_rust_088"
	"STY-RUST-089:check_sty_rust_089"
	"STY-RUST-090:check_sty_rust_090"
	"DOC-003:check_doc_003"
	"DOC-005:check_doc_005"
	"DOC-007:check_doc_007"
	"DOC-008:check_doc_008"
	"STY-SQL-004:check_sty_sql_004"
	"STY-SQL-005:check_sty_sql_005"
	"STY-SQL-006:check_sty_sql_006"
	"STY-SQL-008:check_sty_sql_008"
	"STY-SQL-009:check_sty_sql_009"
	"STY-SQL-010:check_sty_sql_010"
	"STY-SQL-011:check_sty_sql_011"
	"STY-SQL-012:check_sty_sql_012"
	"PERS-022:check_pers_022"
	"TEST-001:check_test_001"
	"TEST-002:check_test_002"
	"TEST-004:check_test_004"
	"TEST-007:check_test_007"
	"TEST-017:check_test_017"
	"TEST-019:check_test_019"
	"TEST-022:check_test_022"
	"TEST-024:check_test_024"
	"TEST-025:check_test_025"
	"TEST-026:check_test_026"
	"TEST-027:check_test_027"
	"TEST-028:check_test_028"
	"TEST-033:check_test_033"
	"TEST-034:check_test_034"
	"TEST-035:check_test_035"
	"TEST-037:check_test_037"
	"TEST-044:check_test_044"
	"TEST-046:check_test_046"
	"TEST-052:check_test_052"
	"TEST-058:check_test_058"
	"TEST-060:check_test_060"
	"TEST-061:check_test_061"
	"TEST-062:check_test_062"
	"TEST-063:check_test_063"
	"OBS-001:check_obs_001"
	"OBS-003:check_obs_003"
	"OBS-004:check_obs_004"
	"OBS-006:check_obs_006"
	"OBS-007:check_obs_007"
	"OBS-008:check_obs_008"
	"STY-RUST-091:check_sty_rust_091"
	"STY-RUST-092:check_sty_rust_092"
	"STY-RUST-093:check_sty_rust_093"
	"STY-RUST-094:check_sty_rust_094"
	"STY-RUST-095:check_sty_rust_095"
	"STY-RUST-096:check_sty_rust_096"
	"STY-RUST-097:check_sty_rust_097"
	"STY-RUST-098:check_sty_rust_098"
	"STY-RUST-099:check_sty_rust_099"
	"STY-RUST-100:check_sty_rust_100"
	"STY-RUST-101:check_sty_rust_101"
	"STY-RUST-102:check_sty_rust_102"
	"STY-RUST-103:check_sty_rust_103"
	"STY-RUST-104:check_sty_rust_104"
	"STY-RUST-105:check_sty_rust_105"
	"STY-RUST-109:check_sty_rust_109"
	"STY-RUST-110:check_sty_rust_110"
	"STY-RUST-111:check_sty_rust_111"
	"STY-RUST-112:check_sty_rust_112"
	"STY-RUST-113:check_sty_rust_113"
	"STY-RUST-114:check_sty_rust_114"
	"STY-RUST-115:check_sty_rust_115"
	"STY-RUST-117:check_sty_rust_117"
	"STY-RUST-118:check_sty_rust_118"
	"STY-RUST-119:check_sty_rust_119"
	"STY-RUST-120:check_sty_rust_120"
	"STY-RUST-121:check_sty_rust_121"
	"STY-RUST-122:check_sty_rust_122"
	"STY-RUST-123:check_sty_rust_123"
	"STY-RUST-124:check_sty_rust_124"
	"STY-RUST-125:check_sty_rust_125"
)

# --- Rulebook ---------------------------------------------------------------

declare -A RULE_SECTION=()
declare -A RULE_TEXT=()

die() {
	printf 'error: %s\n' "$*" >&2
	exit 1
}

die_code() {
	local code="$1"
	shift
	printf 'error: %s\n' "$*" >&2
	exit "$code"
}

usage() {
	cat <<'EOF'
Usage:
  script/rule_enforcer.sh [check [ID...]]  Run every registered check (default), or only the named ones.
  script/rule_enforcer.sh uncovered        List rulebook rules with no check.
  script/rule_enforcer.sh list             List registered rules.
  script/rule_enforcer.sh help             Show this help.

  script/rule_enforcer.sh check STY-RUST-001   Run one rule.
  script/rule_enforcer.sh STY-RUST-001         The same, without the `check` command.

  -v, --verbose   With `check`, list every check that passed, not only failures.

A check is registered in this file as `<ID>:<function>` and reads its own
configuration block from rule_enforcer.yaml through `rule_config <ID>`.
EOF
}

# read_rulebook — parse every rule row of the rulebook into RULE_SECTION and RULE_TEXT.
# A normative section is a `##` heading other than the two preamble sections.
read_rulebook() {
	[ -f "$RULEBOOK" ] || die "missing $RULEBOOK"

	local id section rule
	while IFS=$'\t' read -r id section rule; do
		if [ -n "${RULE_TEXT[$id]+set}" ]; then
			die "duplicate rule id in $RULEBOOK: $id"
		fi
		RULE_SECTION["$id"]="$section"
		RULE_TEXT["$id"]="$rule"
	done < <(awk '
		function trim(s) { gsub(/^[[:space:]]+|[[:space:]]+$/, "", s); return s }

		# The preamble carries process material, not rules; its example row would
		# otherwise duplicate a normative rule.
		BEGIN { preamble["Purpose"] = 1; preamble["How this document is extended"] = 1 }

		/^## / {
			heading = trim(substr($0, 4))
			normative = !(heading in preamble)
			next
		}

		/^\|/ {
			if (!normative) next
			n = split($0, c, "|")
			if (n < 5) next
			id = trim(c[2])
			if (id !~ /^`[A-Z][A-Z-]*-[0-9]+`$/) next
			gsub(/`/, "", id)
			section = trim(c[3])
			# Column four is the Rule; the trailing More info and Enforced by
			# columns are reference data, not part of the statement.
			rule = trim(c[4])
			gsub(/[[:space:]]+/, " ", rule)
			printf "%s\t%s\t%s\n", id, section, trim(rule)
		}
	' "$RULEBOOK")

	[ "${#RULE_TEXT[@]}" -gt 0 ] || die "no rule rows parsed from $RULEBOOK"
}

# print_rule <id> — the shared `ID (Section) — Rule` format for failures, the registered list and the uncovered list.
print_rule() {
	printf '%s (%s) — %s\n' "$1" "${RULE_SECTION[$1]}" "${RULE_TEXT[$1]}"
}

# --- Configuration ----------------------------------------------------------

# require_yq — the harness reads the YAML config through yq, which the dev shell provides.
require_yq() {
	command -v yq >/dev/null 2>&1
}

# load_config — read the whole configuration once into CONFIG_JSON; this is the only yq call.
load_config() {
	CONFIG_JSON=""
	[ -f "$CONFIG" ] && [ -s "$CONFIG" ] || return 0
	if ! require_yq; then
		die_code 2 "required tool not found: yq (run inside the dev shell: devenv shell)"
	fi
	CONFIG_JSON="$(yq -c '.' "$CONFIG")" || {
		CONFIG_JSON=""
		die_code 2 "malformed config: $CONFIG"
	}
}

# rule_config <id> — print the rule's block from rule_enforcer.yaml as compact JSON, or `{}` when the file, the `rules:` map or the block is absent.
rule_config() {
	local id="${1:-}"
	if [ -z "$id" ]; then
		printf 'error: rule_config needs a rule id\n' >&2
		return 2
	fi

	if [ -z "$CONFIG_JSON" ]; then
		printf '{}\n'
		return 0
	fi

	local block
	block="$(jq -c --arg id "$id" '.rules[$id] // {}' <<<"$CONFIG_JSON")" || return 2
	[ -n "$block" ] || block='{}'
	printf '%s\n' "$block"
}

# validate_config — hard-fail on a malformed file; a missing or empty file is valid (all blocks are then `{}`).
# load_config performs the one parse; this publishes the same document to every check.
validate_config() {
	load_config
}

# warn_unknown_config_rules — a `rules:` key absent from the rulebook is a warning, not a failure: the config may lead the registry during development.
warn_unknown_config_rules() {
	[ -n "$CONFIG_JSON" ] || return 0
	local key
	while IFS= read -r key; do
		[ -n "$key" ] || continue
		if [ -z "${RULE_TEXT[$key]+set}" ]; then
			printf 'warning: config references unknown rule id: %s\n' "$key" >&2
		fi
	done < <(jq -r '.rules // {} | keys[]' <<<"$CONFIG_JSON" 2>/dev/null)
}

# --- Helpers -----------------------------------------------------------------

# need_dir / need_file — report a missing path as the check's failure.
need_dir() {
	local id="$1" path="$2"
	[ -d "$path" ] && return 0
	printf 'error: %s: missing %s\n' "$id" "$path" >&2
	return 1
}

need_file() {
	local id="$1" path="$2"
	[ -f "$path" ] && return 0
	printf 'error: %s: missing %s\n' "$id" "$path" >&2
	return 1
}

# scan_short — print the rule's short report on violation; shares the batched ast-grep pass.
scan_short() {
	local id="$1"
	shift
	local key="$*" dir short_file severity
	dir="$(scan_dir "$key")"
	short_file="$dir/${id,,}.short"
	if ! batch_done "$dir"; then
		batch_build "$key" "$@"
	fi
	if [ -f "$dir/.failed" ]; then
		scan_short_raw "$id" "$@"
		return
	fi
	if [ ! -f "$short_file" ]; then
		severity="$(<"$dir/${id,,}.sev")"
		if [ -s "$dir/${id,,}.jsonl" ] && [ "$severity" = "error" ]; then
			jq -r '"\(.file):\(.range.start.line + 1):\(.range.start.column + 1): error[\(.ruleId)]: \(.message // "" | gsub("\\s+"; " "))"' \
				"$dir/${id,,}.jsonl" >"$short_file"
		else
			: >"$short_file"
		fi
	fi
	if [ -s "$short_file" ]; then
		printf '%s\n' "$(<"$short_file")"
		return 1
	fi
	return 0
}

# scan_json — print the rule's JSON match stream; print the tool error and fail on a scan error.
scan_json() {
	local id="$1"
	shift
	local key="$*" dir severity
	dir="$(scan_dir "$key")"
	if ! batch_done "$dir"; then
		batch_build "$key" "$@"
	fi
	if [ -f "$dir/.failed" ]; then
		scan_json_raw "$id" "$@"
		return
	fi
	if [ -s "$dir/${id,,}.jsonl" ]; then
		severity="$(<"$dir/${id,,}.sev")"
		if [ "$severity" = "error" ]; then
			printf '%s\n' "$(<"$dir/${id,,}.jsonl")" >&2
			return 1
		fi
		printf '%s' "$(<"$dir/${id,,}.jsonl")"
		return 0
	fi
	return 0
}

# scan_short_filtered <id> <exclude-regex> <root> <exclusion-glob>... — a scan_short whose output
# drops the lines an `--globs !<file>` exclusion would have hidden. This lets the check share the
# root's batch instead of paying for a second near-identical scan. The exclusion globs are replayed
# when the batch fails and the per-rule fallback runs.
scan_short_filtered() {
	local id="$1"
	local exclude="$2"
	local root="$3"
	shift 3
	local output dir
	local -a fallback=()
	local glob
	for glob in "$@"; do
		fallback+=(--globs "$glob")
	done
	dir="$(scan_dir "$root")"
	if ! batch_done "$dir"; then
		batch_build "$root" "$root"
	fi
	if [ -f "$dir/.failed" ]; then
		if output="$(scan_short_raw "$id" "${fallback[@]}" "$root")"; then
			return 0
		fi
	else
		if output="$(scan_short "$id" "$root")"; then
			return 0
		fi
	fi
	output="$(printf '%s\n' "$output" | grep -vE -- "$exclude" || true)"
	[ -n "$output" ] || return 0
	printf '%s\n' "$output"
	return 1
}

# scan_dir <key> — the deterministic slice directory for one ast-grep argument tuple.
scan_dir() {
	local key="$1"
	printf '%s/batch/%s' "$ENFORCER_TMP" "${key//[^[:alnum:]]/_}"
}

# batch_done <dir> — the slices for this directory are built, or the build already failed.
batch_done() {
	[ -f "$1/.done" ] || [ -f "$1/.failed" ]
}

# batch_build <key> <args...> — one ast-grep pass over the argument tuple, split by rule id into
# `<id>.jsonl` (the raw matches, one per line) and `<id>.sev` (the match severity). The first
# caller builds under `flock`; the rest wait and then read. A failed pass leaves `.failed`, so
# every caller falls back to the per-rule command it used before batching.
batch_build() {
	local key="$1"
	shift
	local dir scan_rc split_rc
	dir="$(scan_dir "$key")"
	mkdir -p "$dir"
	(
		flock 9 || exit 0
		if batch_done "$dir"; then
			exit 0
		fi
		ast-grep scan --config "$SGCONFIG" --filter "$BATCH_FILTER" --json=stream "$@" \
			>"$dir/.stream" 2>"$dir/.err"
		scan_rc=$?
		split_rc=1
		if [ "$scan_rc" -le 1 ]; then
			# jq reads the parsed record ids; `paste` puts each raw line back beside its id,
			# so the JSON is never re-serialised. ast-grep exits 1 when error-severity
			# diagnostics are found, which is a successful scan.
			if jq -r '[.ruleId, .severity] | @tsv' "$dir/.stream" >"$dir/.ids"; then
				if paste -d'\t' "$dir/.ids" "$dir/.stream" |
					awk -F'\t' -v dir="$dir" '
						{
							id = $1
							print $3 >> (dir "/" id ".jsonl")
							if (!(id in seen)) { print $2 > (dir "/" id ".sev"); seen[id] = 1 }
						}
					'; then
					split_rc=0
				fi
			fi
		fi
		rm -f "$dir/.stream" "$dir/.ids"
		if [ "$scan_rc" -le 1 ] && [ "$split_rc" -eq 0 ]; then
			: >"$dir/.done"
		else
			rm -f "$dir"/*.jsonl "$dir"/*.sev
			printf '%s\n' "$scan_rc" >"$dir/.failed"
		fi
		exit 0
	) 9>"$dir/.lock"
}

# scan_short_raw — the per-rule fallback: one rule in short report mode; print ast-grep's output on failure.
scan_short_raw() {
	local id="$1"
	shift
	local output
	if output="$(ast-grep scan --config "$SGCONFIG" --filter "${id,,}" \
		--report-style=short --color=never "$@" 2>&1)"; then
		return 0
	fi
	printf '%s\n' "$output"
	return 1
}

# scan_json_raw — the per-rule fallback: print the rule's JSON match stream; print the tool error and fail on a scan error.
scan_json_raw() {
	local id="$1"
	shift
	local output
	if ! output="$(ast-grep scan --config "$SGCONFIG" --filter "${id,,}" \
		--json=stream "$@" 2>&1)"; then
		printf '%s\n' "$output" >&2
		return 1
	fi
	printf '%s' "$output"
}

# config_list — load a YAML string list into the named array; an absent or empty list is an error.
config_list() {
	local id="$1" key="$2" config
	local -n out="$3"
	config="$(rule_config "$id")" || return 2
	mapfile -t out < <(jq -r --arg key "$key" '.[$key][]?' <<<"$config")
	[ "${#out[@]}" -gt 0 ] && return 0
	printf 'error: %s: rule_enforcer.yaml declares no %s\n' "$id" "$key" >&2
	return 2
}

# require_matches <id> <label> <matches> — fail when a positive rule extracted nothing.
require_matches() {
	[ -n "$3" ] && return 0
	printf 'error: %s: extracted no %s\n' "$1" "$2" >&2
	return 1
}

# decl_roles <file> <line>... — classify the declarations that start at the given 1-based lines by
# the contiguous attribute block above each: `<line>\t<role>\t<gate>`, where `role` is `test` (a test
# attribute marks a test case), `fixture` (`#[fixture]`) or `helper` (neither), and `gate` is `gated`
# when the block also carries `#[cfg(test)]`. A declaration's attributes are siblings in the syntax
# tree, never children, so no ast-grep rule can read them; blank lines and line comments inside the
# run are tolerated, and a multi-line attribute is walked back to its `#[`.
decl_roles() {
	local file="$1"
	shift
	awk -v wanted="$*" '
		BEGIN {
			n_test = split("#[test] #[test( #[tokio::test] #[tokio::test( #[rstest] #[rstest( #[rstest::rstest] #[rstest::rstest( #[traced_test] #[traced_test( #[allure_test] #[allure_test(", test_attrs, " ")
			n_fixture = split("#[fixture] #[fixture( #[rstest::fixture] #[rstest::fixture(", fixture_attrs, " ")
		}
		{ src[NR] = $0 }
		END {
			n = split(wanted, lines, " ")
			for (k = 1; k <= n; k++) {
				start = lines[k] + 0
				if (start < 1) continue
				depth = 0
				first = 0
				for (i = start - 1; i >= 1; i--) {
					t = src[i]
					sub(/^[[:space:]]+/, "", t)
					if (depth == 0) {
						if (t == "" || t ~ /^\/\//) continue
						if (t !~ /^#!?\[/ && t !~ /^[)\]}]/) break
					}
					s = t; opens = gsub(/\[/, "", s)
					s = t; closes = gsub(/\]/, "", s)
					depth += closes - opens
					if (depth < 0) depth = 0
					first = i
				}
				block = ""
				if (first > 0) for (j = first; j < start; j++) block = block " " src[j]
				gsub(/[[:space:]]+/, "", block)
				role = "helper"
				for (q = 1; q <= n_test; q++) if (index(block, test_attrs[q]) > 0) role = "test"
				for (q = 1; q <= n_fixture; q++) if (index(block, fixture_attrs[q]) > 0) role = "fixture"
				gate = (index(block, "#[cfg(test)]") > 0) ? "gated" : "open"
				printf "%d\t%s\t%s\n", start, role, gate
			}
		}
	' "$file"
}

# enclosing_module <line> <starts> <ends> <names> <gates> — the innermost inline module of the
# named arrays that contains the 1-based line, as `<name>\t<gate>`; nothing when the line lies
# outside every module. The arrays are the module records of one file, in file order.
enclosing_module() {
	local line="$1"
	local -n starts="$2" ends="$3" names="$4" gates="$5"
	local i best=-1
	for i in "${!starts[@]}"; do
		if [ "${starts[$i]}" -le "$line" ] && [ "$line" -le "${ends[$i]}" ]; then
			if [ "$best" -lt 0 ] || [ "${starts[$i]}" -gt "${starts[$best]}" ]; then
				best="$i"
			fi
		fi
	done
	[ "$best" -ge 0 ] || return 0
	printf '%s\t%s\n' "${names[$best]}" "${gates[$best]}"
}

# unit_return <type> — true when a return type carries no value: absent, `()`, or `Result<(), _>`.
unit_return() {
	case "$1" in
	"" | "()" | "Result<(),"*) return 0 ;;
	*) return 1 ;;
	esac
}

# datastore_fn <file> <line> — true when the function starting at the 1-based line names a
# datastore type in its signature (a `SqlitePool`, a `Transaction<'static, Sqlite>` or a `sqlx::`
# path). A `seed_*` helper that delegates to other seeds inserts no row itself, so the signature is
# the evidence that it is still a datastore seed and not configuration test data.
datastore_fn() {
	local file="$1" line="$2"
	sed -n "${line},$((line + 30))p" "$file" | sed '/{/q' |
		grep -qE 'Sqlite|sqlx::|Transaction<'
}

# --- Checks -----------------------------------------------------------------

check_sty_rust_001() {
	local id="STY-RUST-001"
	local handler_dir="src/lib/infrastructure/inbound/rest/handler"
	local context name dir
	local -a contexts=()
	local -A is_context=()
	local result=0

	config_list "$id" bounded_contexts contexts || return 2

	need_dir "$id" "$handler_dir" || return 1

	for context in "${contexts[@]}"; do
		is_context["$context"]=1
		if [ ! -f "${handler_dir}/${context}.rs" ]; then
			printf 'error: %s: missing bounded-context module %s\n' "$id" "${handler_dir}/${context}.rs" >&2
			result=1
		fi
		if [ ! -d "${handler_dir}/${context}" ]; then
			printf 'error: %s: missing bounded-context folder %s\n' "$id" "${handler_dir}/${context}" >&2
			result=1
		fi
	done

	while IFS= read -r dir; do
		name="${dir##*/}"
		if [ -z "${is_context[$name]+set}" ]; then
			printf 'error: %s: %s is not a bounded-context folder\n' "$id" "$dir" >&2
			result=1
		fi
	done < <(find "$handler_dir" -mindepth 1 -maxdepth 1 -type d | sort)

	return "$result"
}

check_sty_rust_002() { scan_short STY-RUST-002 --globs 'src/lib/infrastructure/inbound/rest/handler/*/*.rs' src; }

check_sty_rust_003() { scan_short STY-RUST-003 src; }

check_sty_rust_004() { scan_short STY-RUST-004 src; }

check_sty_rust_005() {
	local id="STY-RUST-005"
	local handler_dir="src/lib/infrastructure/inbound/rest/handler"
	local matches declared file fn base matched result=0

	need_dir "$id" "$handler_dir" || return 1

	# sty-rust-005 extracts the handler — the function carrying the endpoint's `#[utoipa::path]` attribute.
	matches="$(scan_json "$id" "$handler_dir")" || return 1
	require_matches "$id" "handler from $handler_dir" "$matches" || return 1

	# The extracted files are read once into a variable, and the per-file check
	# reads them through a here-string: `grep -q` exits on its first match, and a
	# piped writer would then die of SIGPIPE under `set -o pipefail`, turning a
	# match into a failure once the match stream outgrows the pipe buffer.
	matched="$(printf '%s\n' "$matches" | jq -r '.file')"

	# Every file that declares an endpoint must yield a handler.
	declared="$(grep -rl '#\[utoipa::path' "$handler_dir" | sort -u)"
	while IFS= read -r file; do
		[ -n "$file" ] || continue
		if ! grep -qxF "$file" <<<"$matched"; then
			printf 'error: %s: %s declares an endpoint but no handler was extracted\n' "$id" "$file" >&2
			result=1
		fi
	done <<<"$declared"

	while IFS=$'\t' read -r file fn; do
		[ -n "$file" ] || continue
		base="$(basename "$file" .rs)"
		if [ "$fn" != "$base" ]; then
			printf 'error: %s: handler %s in %s must be named %s after the file\n' "$id" "$fn" "$file" "$base" >&2
			result=1
		fi
	done < <(printf '%s\n' "$matches" | jq -r '[.file, .metaVariables.single.FUNC.text] | @tsv')

	return "$result"
}

check_sty_rust_006() { scan_short STY-RUST-006 src; }

check_sty_rust_013() { scan_short STY-RUST-013 src; }

check_sty_rust_014() {
	local id="STY-RUST-014"
	local target="src/lib/domain/port/error.rs"
	local matches file result=0

	# sty-rust-014 extracts every outbound-port error enum declared under src/lib/domain/port/; the file comparison below holds them all to error.rs, so a one-per-port family (e.g. UserRepositoryError beside RepositoryError) is rejected.
	matches="$(scan_json "$id" src/lib/domain/port)" || return 1

	while IFS= read -r file; do
		[ -n "$file" ] || continue
		if [ "$file" != "$target" ]; then
			printf 'error: %s: port error enum must be declared in %s (found in %s)\n' \
				"$id" "$target" "$file" >&2
			result=1
		fi
	done < <(printf '%s\n' "$matches" | jq -r '.file')

	return "$result"
}

check_sty_rust_015() { scan_short STY-RUST-015 src; }

check_sty_rust_016() { need_dir "STY-RUST-016" "src/lib/domain/model" && scan_short STY-RUST-016 "src/lib/domain/model"; }

check_sty_rust_018() { scan_short STY-RUST-018 src; }

check_sty_rust_021() {
	local id="STY-RUST-021"
	local model_dir="src/lib/infrastructure/outbound/sqlx/model"
	local matches file enum field type base expected key result=0
	local -A enums=()

	need_dir "$id" "$model_dir" || return 1

	# sty-rust-021 extracts each sqlx CHECK-constraint enum and each model field; the field-name-to-enum-name pairing happens here because an ast-grep rule cannot relate two identifiers.
	matches="$(scan_json "$id" "$model_dir")" || return 1
	require_matches "$id" "enum or field from $model_dir" "$matches" || return 1

	# Enums declared in this file, keyed by file so an imported enum is not mistaken for the attribute's own type.
	while IFS=$'\t' read -r file enum; do
		[ -n "$enum" ] || continue
		enums["${file}:${enum}"]=1
	done < <(printf '%s\n' "$matches" |
		jq -r 'select(.metaVariables.single.ENUM) | [.file, .metaVariables.single.ENUM.text] | @tsv')

	# A model attribute typed by a local enum must be named after it: UpperCamelCase(field) == enum.
	while IFS=$'\t' read -r file field type; do
		[ -n "$type" ] || continue
		base="${type#Option<}"
		base="${base%>}"
		key="${file}:${base}"
		if [ -z "${enums[$key]+set}" ]; then
			continue
		fi
		expected="$(printf '%s' "$field" |
			awk -F_ '{ for (i = 1; i <= NF; i++) printf "%s%s", toupper(substr($i, 1, 1)), substr($i, 2) }')"
		if [ "$base" != "$expected" ]; then
			printf 'error: %s: %s: enum %s names the %s attribute; expected %s\n' \
				"$id" "$file" "$base" "$field" "$expected" >&2
			result=1
		fi
	done < <(printf '%s\n' "$matches" |
		jq -r 'select(.metaVariables.single.FIELD) | [.file, .metaVariables.single.FIELD.text, .metaVariables.single.TYPE.text] | @tsv')

	return "$result"
}

check_sty_rust_020() { need_dir "STY-RUST-020" "src/lib/infrastructure/inbound/rest/middleware" && scan_short STY-RUST-020 "src/lib/infrastructure/inbound/rest/middleware"; }

check_sty_rust_012() {
	local id="STY-RUST-012"
	local model_dir="src/lib/domain/model"
	local matches file line name base key result=0
	local -A struct_line=()

	need_dir "$id" "$model_dir" || return 1

	# sty-rust-012 extracts each domain error enum and each model struct; the `<Model>Error`-before-`<Model>` pairing happens here because an ast-grep rule cannot relate two identifiers.
	matches="$(scan_json "$id" "$model_dir")" || return 1
	require_matches "$id" "domain error or model struct from $model_dir" "$matches" || return 1

	while IFS=$'\t' read -r file line name; do
		[ -n "$name" ] || continue
		struct_line["${file}:${name}"]="$line"
	done < <(printf '%s\n' "$matches" |
		jq -r 'select(.metaVariables.single.MODEL) | [.file, (.range.start.line|tostring), .metaVariables.single.MODEL.text] | @tsv')

	while IFS=$'\t' read -r file line name; do
		[ -n "$name" ] || continue
		base="${name%Error}"
		if [ "$base" = "$name" ]; then
			continue
		fi
		key="${file}:${base}"
		if [ -z "${struct_line[$key]+set}" ]; then
			printf 'error: %s: %s: domain error enum %s has no model struct %s in the same file\n' \
				"$id" "$file" "$name" "$base" >&2
			result=1
		elif [ "$line" -ge "${struct_line[$key]}" ]; then
			printf 'error: %s: %s: domain error enum %s must be declared before struct %s\n' \
				"$id" "$file" "$name" "$base" >&2
			result=1
		fi
	done < <(printf '%s\n' "$matches" |
		jq -r 'select(.metaVariables.single.ERROR_ENUM) | [.file, (.range.start.line|tostring), .metaVariables.single.ERROR_ENUM.text] | @tsv')

	return "$result"
}

check_sty_rust_017() {
	local id="STY-RUST-017"
	local model_dir="src/lib/domain/model"
	local matches file struct impl name ret key result=0
	local -A fields=()
	# Return types that are never `Copy`: a `&self` getter returning one can only hand back an owned clone, which the rule forbids.
	local owned='^(Option<)?(String|Vec<.*>|Box<.*>|PathBuf|OsString|CString|VecDeque<.*>|LinkedList<.*>|HashMap<.*>|HashSet<.*>|BTreeMap<.*>|BTreeSet<.*>)(>)?$'

	need_dir "$id" "$model_dir" || return 1

	# sty-rust-017 extracts each struct field and each `&self` method; the field-name-to-getter pairing happens here because an ast-grep rule cannot relate two identifiers.
	matches="$(scan_json "$id" "$model_dir")" || return 1
	require_matches "$id" "field or getter from $model_dir" "$matches" || return 1

	# Fields, keyed by the struct that declares them.
	while IFS=$'\t' read -r file struct name; do
		[ -n "$name" ] || continue
		fields["${file}:${struct}:${name}"]=1
	done < <(printf '%s\n' "$matches" |
		jq -r 'select(.metaVariables.single.FIELD) | [.file, .metaVariables.single.STRUCT.text, .metaVariables.single.FIELD.text] | @tsv')

	# A getter is a `&self` method named after a field of the same struct.
	while IFS=$'\t' read -r file impl name ret; do
		[ -n "$name" ] || continue
		key="${file}:${impl}:${name}"
		if [ -z "${fields[$key]+set}" ]; then
			continue
		fi
		if [[ $ret =~ $owned ]]; then
			printf 'error: %s: %s: getter %s returns owned %s; return a borrowed reference or a Copy value\n' \
				"$id" "$file" "$name" "$ret" >&2
			result=1
		fi
	done < <(printf '%s\n' "$matches" |
		jq -r 'select(.metaVariables.single.METHOD) | [.file, .metaVariables.single.IMPL.text, .metaVariables.single.METHOD.text, .metaVariables.single.RET.text] | @tsv')

	return "$result"
}

check_sty_rust_007() { scan_short STY-RUST-007 src; }

check_sty_rust_008() { scan_short STY-RUST-008 src; }

check_sty_rust_009() { scan_short STY-RUST-009 src; }

check_sty_rust_010() { scan_short STY-RUST-010 src; }

check_sty_rust_011() {
	local id="STY-RUST-011"
	local target="src/lib/infrastructure/inbound/rest/api_error.rs"
	local matches file result=0

	# sty-rust-011 is a positive rule: it matches a compliant `enum ApiError` — one not derived with `thiserror`.
	matches="$(scan_json "$id" src)" || return 1

	if [ -z "$matches" ]; then
		printf 'error: %s: ApiError is not declared in %s without a thiserror derive\n' \
			"$id" "$target" >&2
		return 1
	fi

	while IFS= read -r file; do
		[ -n "$file" ] || continue
		if [ "$file" != "$target" ]; then
			printf 'error: %s: ApiError must be declared only in %s (found in %s)\n' \
				"$id" "$target" "$file" >&2
			result=1
		fi
	done < <(printf '%s\n' "$matches" | jq -r '.file')

	return "$result"
}

check_sty_rust_064() { scan_short_filtered STY-RUST-064 '^src/lib/app\.rs:' src '!src/lib/app.rs'; }

check_sty_rust_022() { scan_short STY-RUST-022 src; }

check_sty_rust_023() {
	local id="STY-RUST-023"
	local model_dir="src/lib/infrastructure/outbound/sqlx/model"
	local migrations_dir="migrations"
	local matches raw values enum variants variant value result=0
	local -A allowed=()
	local -a sets=()

	need_dir "$id" "$model_dir" || return 1

	# sty-rust-023 extracts each `sqlx::Type` enum that maps its variants to uppercase SQL strings; the comparison against the allowed values of the SQL CHECK constraints happens here because an ast-grep rule cannot read migrations/.
	matches="$(scan_json "$id" "$model_dir")" || return 1
	require_matches "$id" "SQL CHECK-constraint enum from $model_dir" "$matches" || return 1

	# Every allowed-value set of a SQL `CHECK (... IN ('A', 'B'))` constraint, keyed by its sorted, uppercased values.
	while IFS= read -r raw; do
		[ -n "$raw" ] || continue
		values="$(printf '%s\n' "$raw" |
			grep -oE "'[A-Za-z0-9_]+'" | tr -d "'" |
			tr '[:lower:]' '[:upper:]' | sort | paste -sd, -)"
		[ -n "$values" ] || continue
		allowed["$values"]=1
		sets+=("$values")
	done < <(grep -rhoE "IN \('[A-Za-z0-9_]+'(, *'[A-Za-z0-9_]+')*\)" "$migrations_dir"/*.up.sql 2>/dev/null)

	if [ "${#sets[@]}" -eq 0 ]; then
		printf 'error: %s: no SQL CHECK (... IN (...)) string constraint found in %s\n' "$id" "$migrations_dir" >&2
		return 1
	fi

	while IFS=$'\t' read -r enum variants; do
		[ -n "$enum" ] || continue
		# Naming: every variant is UpperCamelCase.
		while IFS= read -r variant; do
			[ -n "$variant" ] || continue
			if [[ ! $variant =~ ^[A-Z][A-Za-z0-9]*$ ]]; then
				printf 'error: %s: %s: variant %s is not UpperCamelCase\n' \
					"$id" "$enum" "$variant" >&2
				result=1
			fi
		done <<<"$(printf '%s' "$variants" | tr ',' '\n')"

		# Cardinality: the variants, uppercased, are exactly one constraint's allowed values.
		value="$(printf '%s' "$variants" | tr ',' '\n' |
			tr '[:lower:]' '[:upper:]' | sort | paste -sd, -)"
		if [ -z "${allowed[$value]+set}" ]; then
			printf 'error: %s: %s: variants (%s) do not name one variant per allowed CHECK constraint value\n' \
				"$id" "$enum" "$variants" >&2
			result=1
		fi
	done < <(printf '%s\n' "$matches" |
		jq -r '[.metaVariables.single.ENUM.text,
			([.metaVariables.multi.VARIANTS[].text | select(test("^[A-Za-z_][A-Za-z0-9_]*$"))] | join(","))] | @tsv')

	return "$result"
}

check_sty_rust_024() { scan_short STY-RUST-024 src; }

check_sty_rust_025() { scan_short STY-RUST-025 src; }

check_sty_rust_026() { scan_short STY-RUST-026 src; }

check_sty_rust_027() { scan_short STY-RUST-027 src; }

check_sty_rust_028() { scan_short STY-RUST-028 src; }

# check_sty_rust_029 — a zero-argument value builder in a test module is an rstest #[fixture]
# function (TechnicalDesign.md § 5, STY-RUST-029). A function inside a #[cfg(test)] mod tests that
# is not a test case, not a #[fixture], not a seed_*/assert_* helper (STY-RUST-088, STY-RUST-087),
# takes no parameters and returns a value other than () or Result<(), _> builds a fixed value: the
# test must inject it. A builder that takes a runtime parameter cannot be a fixture (rstest
# resolves a fixture argument as another fixture, never as a caller-supplied value), so it stays a
# function. The attribute block above the function decides test and fixture status and the module
# extent decides membership, because an ast-grep rule reads neither.
check_sty_rust_029() {
	local id="STY-RUST-029"
	local matches mods items file record start end name line ret role gate result=0
	local module mod_name
	local i
	local -a records=() mod_starts=() mod_ends=() mod_names=() mod_gates=() starts=() item_lines=()
	local -A role_of=() gate_of=()

	need_dir "$id" src || return 1

	# sty-rust-029 extracts every value-returning free function and every inline module.
	matches="$(scan_json "$id" src)" || return 1
	require_matches "$id" "value-returning function or inline module from src" "$matches" || return 1

	mods="$(printf '%s\n' "$matches" | jq -r 'select(.metaVariables.single.MOD) |
		[.file, ((.range.start.line + 1) | tostring), ((.range.end.line + 1) | tostring),
		 .metaVariables.single.MOD.text] | @tsv' | sort -t$'\t' -k1,1 -k2,2n)"
	items="$(printf '%s\n' "$matches" | jq -r 'select(.metaVariables.single.FN) |
		[.file, ((.range.start.line + 1) | tostring), .metaVariables.single.FN.text,
		 (.metaVariables.single.RET.text // ""), (.metaVariables.single.PARAMS.text // "()")] |
		@tsv' | sort -t$'\t' -k1,1 -k2,2n)"

	# One attribute-block read and one module scan per file: the awk pass is the expensive part.
	while IFS= read -r file; do
		[ -n "$file" ] || continue
		mapfile -t records < <(printf '%s\n' "$mods" | awk -F'\t' -v f="$file" '$1 == f')
		[ "${#records[@]}" -gt 0 ] || continue
		mod_starts=() mod_ends=() mod_names=() mod_gates=() starts=()
		for record in "${records[@]}"; do
			IFS=$'\t' read -r _ start end name <<<"$record"
			mod_starts+=("$start") mod_ends+=("$end") mod_names+=("$name") starts+=("$start")
		done
		item_lines=()
		mapfile -t item_lines < <(printf '%s\n' "$items" | awk -F'\t' -v f="$file" '$1 == f { print $2 }')
		[ "${#item_lines[@]}" -gt 0 ] || continue
		starts+=("${item_lines[@]}")
		role_of=() gate_of=()
		while IFS=$'\t' read -r line role gate; do
			role_of["$file:$line"]="$role" gate_of["$file:$line"]="$gate"
		done < <(decl_roles "$file" "${starts[@]}")
		for ((i = 0; i < ${#mod_starts[@]}; i++)); do
			record="$file:${mod_starts[$i]}"
			mod_gates+=("${gate_of[$record]:-open}")
		done
		while IFS=$'\t' read -r _ line name ret params; do
			[ -n "$name" ] || continue
			# A parameterised builder cannot be injected: rstest resolves every
			# fixture argument as another fixture, never as a runtime value.
			[ "$params" = "()" ] || continue
			[ "${role_of["$file:$line"]:-helper}" = "helper" ] || continue
			case "$name" in
			seed_* | assert_*) continue ;;
			esac
			unit_return "$ret" && continue
			module="$(enclosing_module "$line" mod_starts mod_ends mod_names mod_gates)"
			[ -n "$module" ] || continue
			IFS=$'\t' read -r mod_name gate <<<"$module"
			[ "$gate" = "gated" ] && [ "$mod_name" = "tests" ] || continue
			printf 'error: %s: %s:%s: %s builds a fixed value; make it an rstest #[fixture] and inject it\n' \
				"$id" "$file" "$line" "$name" >&2
			result=1
		done < <(printf '%s\n' "$items" | awk -F'\t' -v f="$file" '$1 == f')
	done < <(printf '%s\n' "$mods" | cut -f1 | sort -u)

	return "$result"
}

check_sty_rust_030() { scan_short STY-RUST-030 src; }

check_sty_rust_031() { scan_short STY-RUST-031 src/lib/application/use_case; }

check_sty_rust_032() { scan_short STY-RUST-032 src/lib/application/use_case; }

check_sty_rust_033() { scan_short STY-RUST-033 src; }

check_sty_rust_034() { scan_short STY-RUST-034 src; }

check_sty_rust_036() { scan_short_filtered STY-RUST-036 '^(src/lib/infrastructure/|src/lib/infrastructure\.rs:|src/lib/app\.rs:)' src '!src/lib/infrastructure/**' '!src/lib/infrastructure.rs' '!src/lib/app.rs'; }

check_sty_rust_037() {
	local id="STY-RUST-037"
	local target="src/lib/application/use_case"
	local matches file func enc key line a b i text result=0
	local -a lines=()
	local -A begins=()
	local -A function_of=()

	need_dir "$id" "$target" || return 1

	# sty-rust-037 extracts every unit-of-work `begin()` call with the function that encloses it; counting and ordering happen here because an ast-grep rule cannot compare two matches.
	matches="$(scan_json "$id" "$target")" || return 1
	[ -n "$matches" ] || return 0

	while IFS=$'\t' read -r file enc func line; do
		[ -n "$file" ] || continue
		key="${file}:${enc}"
		begins["$key"]+="${line}"$'\n'
		function_of["$key"]="$func"
	done < <(printf '%s\n' "$matches" |
		jq -r '[.file, ((.metaVariables.single.ENCLOSING.range.start.line) | tostring),
			.metaVariables.single.FUNC.text, ((.range.start.line + 1) | tostring)] | @tsv')

	# A function may open more than one unit of work only when every earlier one is consumed before the next opens (commit/rollback, or a helper such as discard/drop that wraps them): two live units of work are two concurrent transactions and break atomicity.
	for key in "${!begins[@]}"; do
		mapfile -t lines < <(printf '%s' "${begins[$key]}" | sort -n)
		if [ "${#lines[@]}" -lt 2 ]; then
			continue
		fi
		file="${key%:*}"
		for ((i = 1; i < ${#lines[@]}; i++)); do
			a="${lines[$((i - 1))]}"
			b="${lines[$i]}"
			text="$(sed -n "$((a + 1)),$((b - 1))p" "$file")"
			if ! printf '%s\n' "$text" |
				grep -Eq '\.(commit|rollback)[[:space:]]*\(\)|(^|[^[:alnum:]_])(discard|drop)[[:space:]]*\('; then
				printf 'error: %s: %s: %s() opens a second unit of work before the previous one is consumed\n' \
					"$id" "$file" "${function_of[$key]}" >&2
				result=1
			fi
		done
	done

	return "$result"
}

check_sty_rust_039() { scan_short STY-RUST-039 src; }

check_sty_rust_040() { need_file "STY-RUST-040" "src/lib/domain/port/unit_of_work.rs" && scan_short STY-RUST-040 "src/lib/domain/port/unit_of_work.rs"; }

check_sty_rust_041() {
	local id="STY-RUST-041"
	local target="src/lib/domain/port/unit_of_work.rs"
	local matches line name second="" count=0 result=0

	need_file "$id" "$target" || return 1

	# sty-rust-041 extracts every top-level trait declaration in the unit-of-work port file; the "second" position is compared here because an ast-grep rule cannot relate two declarations.
	matches="$(scan_json "$id" "$target")" || return 1

	while IFS=$'\t' read -r line name; do
		[ -n "$name" ] || continue
		count=$((count + 1))
		if [ "$count" -eq 2 ]; then
			second="$name"
		fi
	done < <(printf '%s\n' "$matches" |
		jq -r '[.range.start.line, .metaVariables.single.NAME.text] | @tsv' | sort -n)

	if [ "$count" -lt 2 ] || [ "$second" != "UnitOfWorkFactory" ]; then
		printf 'error: %s: %s must declare UnitOfWorkFactory as the second trait\n' \
			"$id" "$target" >&2
		result=1
	fi

	return "$result"
}

check_sty_rust_042() {
	local id="STY-RUST-042"
	local matches file func sql table_name cols identity returning result=0

	need_dir "$id" "src/lib/infrastructure/outbound/sqlx" || return 1

	# sty-rust-042 extracts every `INSERT INTO` of a repository adapter `create` together with the enclosing function; the identity-column check happens here because an ast-grep rule cannot read inside the SQL string.
	matches="$(scan_json "$id" --globs 'src/lib/infrastructure/outbound/sqlx/*_repository.rs' --globs '!src/lib/infrastructure/outbound/sqlx/configuration_repository.rs' src)" || return 1
	require_matches "$id" "repository create insert" "$matches" || return 1

	while IFS=$'\t' read -r file func sql; do
		[ -n "$sql" ] || continue
		# The identity column of the table named by `INSERT INTO <table>` is `<table>_id`: the datastore assigns it, so `create` must neither bind it nor omit it from `RETURNING`.
		table_name="$(printf '%s' "$sql" |
			sed -n 's/.*INSERT INTO[[:space:]]*\([A-Za-z_][A-Za-z0-9_]*\)[[:space:]]*(.*/\1/p')"
		cols="$(printf '%s' "$sql" |
			sed -n 's/.*INSERT INTO[[:space:]]*[A-Za-z_][A-Za-z0-9_]*[[:space:]]*(\([^)]*\)).*/\1/p')"
		identity="${table_name}_id"
		if printf '%s' "$cols" | tr ',' '\n' | grep -Eq "^[[:space:]]*${identity}[[:space:]]*$"; then
			printf 'error: %s: %s: %s must not bind the identity column %s\n' \
				"$id" "$file" "$func" "$identity" >&2
			result=1
		fi
		returning="${sql#*RETURNING}"
		if ! printf '%s' "$returning" | grep -Eq "(^|[ ,])${identity}([ ,\"]|$)"; then
			printf 'error: %s: %s: %s must return the identity column %s\n' \
				"$id" "$file" "$func" "$identity" >&2
			result=1
		fi
	done < <(printf '%s\n' "$matches" |
		jq -r '[.file, .metaVariables.single.FUNC.text, (.text | gsub("\\s+"; " "))] | @tsv')

	return "$result"
}

check_sty_rust_043() { scan_short STY-RUST-043 src; }

check_sty_rust_044() { scan_short STY-RUST-044 src; }

check_sty_rust_045() { scan_short STY-RUST-045 src; }

check_sty_rust_046() { scan_short STY-RUST-046 src; }

check_sty_rust_047() { scan_short STY-RUST-047 src; }

check_sty_rust_048() {
	local id="STY-RUST-048"
	local mapping="src/lib/infrastructure/outbound/sqlx/error_mapping.rs"
	local result=0

	need_file "$id" "$mapping" || return 1

	# Clause 1: sqlx types never cross into the domain or application layers.
	scan_short STY-RUST-048 src || result=1

	# Clause 2: sqlx::Error is mapped to RepositoryError in error_mapping.rs.
	if ! grep -qE '^use sqlx::Error;' "$mapping" ||
		! grep -qE '^impl From<Error> for RepositoryError\b' "$mapping"; then
		printf 'error: %s: %s must map sqlx::Error to RepositoryError\n' "$id" "$mapping" >&2
		result=1
	fi

	return "$result"
}

check_sty_rust_049() { scan_short STY-RUST-049 --globs 'src/lib/domain/port/*_repository.rs' src; }

check_sty_rust_050() { scan_short STY-RUST-050 src; }

check_sty_rust_051() { scan_short STY-RUST-051 src; }

check_sty_rust_052() { scan_short STY-RUST-052 src; }

check_sty_rust_053() {
	local id="STY-RUST-053"
	local use_case_dir="src/lib/application/use_case"
	local matches file trait impl_type base expected result=0 count=0

	need_dir "$id" "$use_case_dir" || return 1

	# sty-rust-053 extracts each use-case trait implementation; the trait-to-struct comparison happens here because an ast-grep rule cannot strip the `UseCase` suffix from one identifier and compare it to another.
	matches="$(scan_json "$id" "$use_case_dir")" || return 1
	require_matches "$id" "use-case implementation from $use_case_dir" "$matches" || return 1

	while IFS=$'\t' read -r file trait impl_type; do
		[ -n "$trait" ] || continue
		count=$((count + 1))
		expected="${trait%UseCase}"
		base="${impl_type%%<*}"
		if [ "$base" != "$expected" ]; then
			printf 'error: %s: %s: %s implements %s; expected the implementation to be named %s\n' \
				"$id" "$file" "$base" "$trait" "$expected" >&2
			result=1
		fi
	done < <(printf '%s\n' "$matches" |
		jq -r '[.file, .metaVariables.single.TRAIT.text, .metaVariables.single.TYPE.text] | @tsv')

	if [ "$count" -eq 0 ]; then
		printf 'error: %s: extracted no use-case implementation from %s\n' "$id" "$use_case_dir" >&2
		return 1
	fi

	return "$result"
}

check_sty_rust_054() { need_dir "STY-RUST-054" "src/lib/application/port" && scan_short STY-RUST-054 "src/lib/application/port"; }

check_sty_rust_055() { scan_short STY-RUST-055 src; }

check_sty_rust_056() { need_dir "STY-RUST-056" "src/lib/application/port" && scan_short STY-RUST-056 --globs 'src/lib/application/port/*.rs' --globs '!src/lib/application/port/*_use_case_factory.rs' src; }

check_sty_rust_057() { need_dir "STY-RUST-057" "src/lib/application/port" && scan_short STY-RUST-057 "src/lib/application/port"; }

check_sty_rust_058() {
	local id="STY-RUST-058"
	local port_dir="src/lib/application/port"
	local method_re='^fn ([a-z_][a-z0-9_]*)\(&self\) -> Arc<dyn ([A-Za-z0-9_]+)>;$'
	local matches file expected trait bounds line text method use_case result=0

	need_dir "$id" "$port_dir" || return 1

	# sty-rust-058 extracts each use-case-factory trait and each accessor declared inside one; the trait's file, name, supertraits and the accessor's signature are paired here because an ast-grep rule cannot see a file path or relate two identifiers.
	matches="$(scan_json "$id" src)" || return 1
	require_matches "$id" "use-case-factory trait under $port_dir" "$matches" || return 1

	# Every factory port file lives directly in the port directory.
	while IFS= read -r file; do
		[ -n "$file" ] || continue
		if [ "$(dirname "$file")" != "$port_dir" ]; then
			printf 'error: %s: factory port file must be %s/<context>_use_case_factory.rs (found %s)\n' \
				"$id" "$port_dir" "$file" >&2
			result=1
		fi
	done < <(find src -name '*_use_case_factory.rs' | sort)

	# The trait is named <Context>UseCaseFactory, is Send + Sync, carries the automock attribute, and lives in <context>_use_case_factory.rs.
	while IFS=$'\t' read -r file line trait bounds; do
		[ -n "$trait" ] || continue
		expected="${port_dir}/$(printf '%s' "$trait" |
			sed -E 's/UseCaseFactory$//' |
			sed -E 's/([a-z0-9])([A-Z])/\1_\2/g' |
			tr '[:upper:]' '[:lower:]')_use_case_factory.rs"
		if [ "$file" != "$expected" ]; then
			printf 'error: %s: %s: factory trait %s must be declared in %s\n' \
				"$id" "$file" "$trait" "$expected" >&2
			result=1
		fi
		if [[ " $bounds " != *" Send "* ]] || [[ " $bounds " != *" Sync "* ]]; then
			printf 'error: %s: %s: factory trait %s must be Send + Sync (found: %s)\n' \
				"$id" "$file" "$trait" "${bounds:-none}" >&2
			result=1
		fi
		if ! grep -qF '#[cfg_attr(test, mockall::automock)]' "$file"; then
			printf 'error: %s: %s: factory trait %s must carry #[cfg_attr(test, mockall::automock)]\n' \
				"$id" "$file" "$trait" >&2
			result=1
		fi
	done < <(printf '%s\n' "$matches" | jq -r '
		select(.metaVariables.single.TRAIT) |
		[.file, (.range.start.line | tostring),
		 .metaVariables.single.TRAIT.text,
		 ([.metaVariables.multi.BOUNDS[]?.text] | join(" "))] | @tsv')

	# Every factory port file declares its own factory trait.
	while IFS= read -r file; do
		[ -n "$file" ] || continue
		expected="$(basename "$file" _use_case_factory.rs |
			awk -F_ '{ for (i = 1; i <= NF; i++) printf "%s%s", toupper(substr($i, 1, 1)), substr($i, 2) }')UseCaseFactory"
		if ! printf '%s\n' "$matches" | jq -e -s --arg f "$file" --arg t "$expected" \
			'any(.[]; .file == $f and .metaVariables.single.TRAIT.text == $t)' >/dev/null; then
			printf 'error: %s: %s must declare trait %s\n' "$id" "$file" "$expected" >&2
			result=1
		fi
	done < <(find "$port_dir" -maxdepth 1 -name '*_use_case_factory.rs' | sort)

	# Each accessor is named after the use case it returns.
	while IFS=$'\t' read -r file line text; do
		[ -n "$text" ] || continue
		if [[ $text =~ $method_re ]]; then
			method="${BASH_REMATCH[1]}"
			use_case="${BASH_REMATCH[2]}"
			expected="$(printf '%s' "$method" |
				awk -F_ '{ for (i = 1; i <= NF; i++) printf "%s%s", toupper(substr($i, 1, 1)), substr($i, 2) }')UseCase"
			if [ "$use_case" != "$expected" ]; then
				printf 'error: %s: %s: accessor %s must return Arc<dyn %s> (found Arc<dyn %s>)\n' \
					"$id" "$file" "$method" "$expected" "$use_case" >&2
				result=1
			fi
			if ! grep -rqE "(pub(\(crate\))? )?trait ${use_case}\b" "$port_dir"; then
				printf 'error: %s: %s: accessor %s returns %s, not a use-case trait under %s\n' \
					"$id" "$file" "$method" "$use_case" "$port_dir" >&2
				result=1
			fi
		else
			printf 'error: %s: %s: accessor has an unexpected signature: %s\n' \
				"$id" "$file" "$text" >&2
			result=1
		fi
	done < <(printf '%s\n' "$matches" | jq -r '
		select(.metaVariables.single.TRAIT | not) |
		[.file, (.range.start.line | tostring), .text] | @tsv')

	return "$result"
}

check_sty_rust_059() {
	local id="STY-RUST-059"
	local factory_dir="src/lib/infrastructure/use_case_factory"
	local matches file name base expected field type result=0
	local -A struct_name=()
	local -A has_uow=()
	local -A has_config=()
	local -A reads_config=()

	need_dir "$id" "$factory_dir" || return 1

	# sty-rust-059 extracts each factory adapter struct and each of its fields; the file-name-to-struct-name pairing and the field-type checks happen here because an ast-grep rule cannot see the file it is matching in.
	matches="$(scan_json "$id" "$factory_dir")" || return 1
	require_matches "$id" "factory struct from $factory_dir" "$matches" || return 1

	# The factory struct of each file, keyed by file.
	while IFS=$'\t' read -r file name; do
		[ -n "$name" ] || continue
		struct_name["$file"]="$name"
	done < <(printf '%s\n' "$matches" |
		jq -r 'select(.metaVariables.single.FACTORY) | [.file, .metaVariables.single.FACTORY.text] | @tsv')

	# The field types each file declares.
	while IFS=$'\t' read -r file field type; do
		[ -n "$field" ] || continue
		case "$type" in
		'Arc<SqlxUnitOfWorkFactory>') has_uow["$file"]=1 ;;
		'Arc<Configuration>') has_config["$file"]=1 ;;
		esac
	done < <(printf '%s\n' "$matches" |
		jq -r 'select(.metaVariables.single.FIELD) | [.file, .metaVariables.single.FIELD.text, .metaVariables.single.TYPE.text] | @tsv')

	# A factory whose accessors read the immutable configuration must hold it.
	while IFS= read -r file; do
		[ -n "$file" ] || continue
		if grep -q 'self\.configuration\.' "$file"; then
			reads_config["$file"]=1
		fi
	done < <(printf '%s\n' "$matches" | jq -r '.file' | sort -u)

	# Every factory file declares the Runtime<Context>UseCaseFactory struct named after its context, holding the unit-of-work factory and, when its accessors read the configuration, that configuration.
	while IFS= read -r file; do
		[ -n "$file" ] || continue
		base="$(basename "$file" .rs)"
		expected="Runtime$(printf '%s' "$base" |
			awk -F_ '{ for (i = 1; i <= NF; i++) printf "%s%s", toupper(substr($i, 1, 1)), substr($i, 2) }')UseCaseFactory"
		name="${struct_name[$file]:-}"
		if [ -z "$name" ]; then
			printf 'error: %s: %s declares no factory struct\n' "$id" "$file" >&2
			result=1
			continue
		fi
		if [ "$name" != "$expected" ]; then
			printf 'error: %s: %s: factory struct %s must be named %s after the file\n' \
				"$id" "$file" "$name" "$expected" >&2
			result=1
		fi
		if [ -z "${has_uow[$file]+set}" ]; then
			printf 'error: %s: %s: factory struct %s must hold the unit-of-work factory (Arc<SqlxUnitOfWorkFactory>)\n' \
				"$id" "$file" "$name" >&2
			result=1
		fi
		if [ -n "${reads_config[$file]+set}" ] && [ -z "${has_config[$file]+set}" ]; then
			printf 'error: %s: %s: factory struct %s reads the configuration but does not hold Arc<Configuration>\n' \
				"$id" "$file" "$name" >&2
			result=1
		fi
	done < <(find "$factory_dir" -maxdepth 1 -name '*.rs' | sort)

	return "$result"
}

check_sty_rust_060() {
	local id="STY-RUST-060"
	local factory_dir="src/lib/infrastructure/use_case_factory"
	local file name struct_block result=0
	local -a forbidden=()

	need_dir "$id" "$factory_dir" || return 1

	while IFS= read -r file; do
		[ -n "$file" ] || continue

		# Types the file imports from the application, domain-port or outbound layers are use cases and adapters: the factory must build them per use, never store them.
		forbidden=()
		while IFS= read -r name; do
			[ -n "$name" ] || continue
			[ "$name" = "SqlxUnitOfWorkFactory" ] && continue
			forbidden+=("$name")
		done < <(grep -oE 'crate::(application|domain::port|infrastructure::outbound)::[A-Za-z0-9_:]+' "$file" |
			sed 's/.*:://' | sort -u)

		# The long-lived factory struct's own fields, up to its closing brace.
		struct_block="$(awk '/^[[:space:]]*(pub(\([^)]*\))? )?struct [A-Za-z0-9_]+ ?\{/{f=1} f{print} f&&/^}/{f=0}' "$file")"

		if [ "${#forbidden[@]}" -gt 0 ]; then
			for name in "${forbidden[@]}"; do
				if printf '%s\n' "$struct_block" | grep -qE ":.*\b${name}\b"; then
					printf 'error: %s: %s: the factory struct stores %s; build it in the accessor instead\n' \
						"$id" "$file" "$name" >&2
					result=1
				fi
			done
		fi
	done < <(find "$factory_dir" -maxdepth 1 -name '*.rs' | sort)

	return "$result"
}

check_sty_rust_061() { need_dir "STY-RUST-061" "src/lib/infrastructure/use_case_factory" && scan_short STY-RUST-061 "src/lib/infrastructure/use_case_factory"; }

check_sty_rust_062() {
	local id="STY-RUST-062"
	local app_state="src/lib/infrastructure/inbound/rest/app_state.rs"
	local server="src/lib/app.rs"
	local matches app_matches file bindings binding_count binding executions result=0

	need_file "$id" "$app_state" || return 1

	# sty-rust-062 is a positive rule: it matches the compliant `AppState` field and the composition root's `LoadConfiguration` binding. It scans all of `src` so the file comparison below also catches an `AppState` declared in the wrong file.
	matches="$(scan_json "$id" src)" || return 1
	# Clause A: AppState stores the immutable configuration as `Arc<Configuration>`. The rule is positive, so a missing match is the violation.
	app_matches="$(printf '%s\n' "$matches" |
		jq -c 'select(.metaVariables.single.VAR | not)')"
	if [ -z "$app_matches" ]; then
		printf 'error: %s: AppState does not store the configuration as Arc<Configuration>\n' \
			"$id" >&2
		return 1
	fi
	while IFS= read -r file; do
		[ -n "$file" ] || continue
		if [ "$file" != "$app_state" ]; then
			printf 'error: %s: AppState must be declared in %s (found in %s)\n' \
				"$id" "$app_state" "$file" >&2
			result=1
		fi
	done < <(printf '%s\n' "$app_matches" | jq -r '.file')

	# Clause B: LoadConfiguration runs once at startup.
	bindings="$(printf '%s\n' "$matches" |
		jq -r --arg file "$server" \
			'select(.metaVariables.single.VAR and (.file == $file)) | .metaVariables.single.VAR.text')"
	binding_count="$(printf '%s\n' "$bindings" | grep -c .)"
	if [ "$binding_count" -ne 1 ]; then
		printf 'error: %s: %s must bind LoadConfiguration exactly once at startup (found %s)\n' \
			"$id" "$server" "$binding_count" >&2
		result=1
	fi
	if [ "$binding_count" -eq 1 ]; then
		binding="$(printf '%s\n' "$bindings" | head -n 1)"
		executions="$(grep -cF "${binding}.execute(" "$server")"
		if [ "$executions" -ne 1 ]; then
			printf 'error: %s: LoadConfiguration must run exactly once at startup (found %s execute call(s) on %s in %s)\n' \
				"$id" "$executions" "$binding" "$server" >&2
			result=1
		fi
	fi

	return "$result"
}

check_sty_rust_063() {
	local id="STY-RUST-063"
	local long_lived="src/lib/infrastructure"
	local matches file field type result=0
	local -a forbidden_names=("pepper" "secret" "ttl" "jwt_secret" "jwt_ttl")

	need_dir "$id" "$long_lived" || return 1

	# sty-rust-063 extracts every field of a long-lived adapter struct in the inbound layer and the use-case factories.
	matches="$(scan_json "$id" src)" || return 1
	require_matches "$id" "long-lived adapter field from $long_lived" "$matches" || return 1

	while IFS=$'\t' read -r file field type; do
		[ -n "$field" ] || continue
		if printf '%s' "$type" | grep -Eq '(^|[^A-Za-z0-9_])(JwtTokenProvider|Argon2PasswordHasher)([^A-Za-z0-9_]|$)'; then
			printf 'error: %s: %s: long-lived adapter caches %s in field %s; read it from the live configuration\n' \
				"$id" "$file" "$type" "$field" >&2
			result=1
			continue
		fi
		for name in "${forbidden_names[@]}"; do
			if [ "$field" = "$name" ]; then
				printf 'error: %s: %s: long-lived adapter caches the configuration value %s; read it from the live configuration\n' \
					"$id" "$file" "$field" >&2
				result=1
			fi
		done
	done < <(printf '%s\n' "$matches" |
		jq -r '[.file, .metaVariables.single.FIELD.text, (.metaVariables.single.TYPE.text | gsub("\\s+"; ""))] | @tsv')

	return "$result"
}

check_sty_rust_065() {
	local id="STY-RUST-065"
	local app_state="src/lib/infrastructure/inbound/rest/app_state.rs"
	local matches structs getters refs file name ret body result=0
	local clone_re='^Arc::clone\(&self\.[A-Za-z_][A-Za-z0-9_]*\)$'

	need_file "$id" "$app_state" || return 1

	# sty-rust-065 extracts the AppState struct, its `&self` getters and its FromRef impls; the single-declaration, file-location and getter-return decisions happen here because an ast-grep rule cannot see the file it matched in and cannot classify a polymorphic return type.
	matches="$(scan_json "$id" src)" || return 1
	require_matches "$id" "AppState declaration from src" "$matches" || return 1

	structs="$(printf '%s\n' "$matches" | jq -c 'select(.metaVariables.multi.FIELDS)')"
	getters="$(printf '%s\n' "$matches" | jq -c 'select(.metaVariables.single.GETTER)')"
	refs="$(printf '%s\n' "$matches" | jq -c 'select(.metaVariables.single.REF)')"

	# Clause A: AppState is the single state struct, declared in app_state.rs.
	if [ "$(printf '%s\n' "$structs" | grep -c .)" -ne 1 ]; then
		printf 'error: %s: expected exactly one AppState declaration, found %s\n' \
			"$id" "$(printf '%s\n' "$structs" | grep -c .)" >&2
		result=1
	fi
	if [ -n "$structs" ]; then
		while IFS= read -r file; do
			[ -n "$file" ] || continue
			if [ "$file" != "$app_state" ]; then
				printf 'error: %s: AppState must be declared in %s (found in %s)\n' \
					"$id" "$app_state" "$file" >&2
				result=1
			fi
		done < <(printf '%s\n' "$structs" | jq -r '.file')
	fi

	# Clause B: every FromRef impl for AppState is declared with it.
	if [ -n "$refs" ]; then
		while IFS= read -r file; do
			[ -n "$file" ] || continue
			if [ "$file" != "$app_state" ]; then
				printf 'error: %s: FromRef<AppState> impl must be declared in %s (found in %s)\n' \
					"$id" "$app_state" "$file" >&2
				result=1
			fi
		done < <(printf '%s\n' "$refs" | jq -r '.file')
	fi

	# Clause C: every getter returns an Arc clone of a stored field.
	while IFS=$'\t' read -r file name ret body; do
		[ -n "$name" ] || continue
		if ! printf '%s' "$ret" | grep -q '^Arc<'; then
			printf 'error: %s: %s: getter %s returns %s; getters return an Arc clone, never a borrow\n' \
				"$id" "$file" "$name" "$ret" >&2
			result=1
			continue
		fi
		body="$(printf '%s' "$body" | tr -s '[:space:]' ' ' | sed -e 's/^ //' -e 's/ $//')"
		if ! [[ $body =~ $clone_re ]]; then
			printf 'error: %s: %s: getter %s returns %s but does not clone the stored Arc: %s\n' \
				"$id" "$file" "$name" "$ret" "$body" >&2
			result=1
		fi
	done < <(printf '%s\n' "$getters" |
		jq -r '[.file, .metaVariables.single.GETTER.text, .metaVariables.single.RET.text, .metaVariables.multi.BODY[0].text] | @tsv')

	return "$result"
}

check_sty_rust_066() {
	local id="STY-RUST-066"
	local port_dir="src/lib/domain/port"
	local matches trait bounds file result=0 changed super
	local -A supertraits=()
	local -A send_sync=()
	local -A flagged=()

	need_dir "$id" "$port_dir" || return 1

	# sty-rust-066 extracts every outbound-port trait with its supertrait bounds; whether a trait is `Send + Sync` directly or through a supertrait is resolved here because an ast-grep rule cannot follow a supertrait.
	matches="$(scan_json "$id" src)" || return 1
	require_matches "$id" "outbound port trait from $port_dir" "$matches" || return 1

	while IFS=$'\t' read -r file trait bounds; do
		[ -n "$trait" ] || continue
		supertraits["$trait"]="$bounds"
		if [[ " $bounds " == *" Send "* ]] && [[ " $bounds " == *" Sync "* ]]; then
			send_sync["$trait"]=1
		fi
	done < <(printf '%s\n' "$matches" | jq -r '
		[.file, .metaVariables.single.TRAIT.text,
		 ([.metaVariables.multi.BOUNDS[]?.text] | join(" "))] | @tsv')

	# A supertrait that is itself `Send + Sync` makes the trait `Send + Sync`.
	changed=1
	while [ "$changed" -eq 1 ]; do
		changed=0
		for trait in "${!supertraits[@]}"; do
			[ -n "${send_sync[$trait]+set}" ] && continue
			for super in "${!send_sync[@]}"; do
				if [[ " ${supertraits[$trait]} " == *" $super "* ]]; then
					send_sync["$trait"]=1
					changed=1
					break
				fi
			done
		done
	done

	while IFS=$'\t' read -r file trait bounds; do
		[ -n "$trait" ] || continue
		if [ -z "${send_sync[$trait]+set}" ] && [ -z "${flagged[$trait]+set}" ]; then
			printf 'error: %s: %s: outbound port trait %s must be Send + Sync (found: %s)\n' \
				"$id" "$file" "$trait" "${bounds:-none}" >&2
			flagged["$trait"]=1
			result=1
		fi
	done < <(printf '%s\n' "$matches" | jq -r '
		[.file, .metaVariables.single.TRAIT.text,
		 ([.metaVariables.multi.BOUNDS[]?.text] | join(" "))] | @tsv')

	return "$result"
}

check_sty_rust_067() {
	local id="STY-RUST-067"
	local port_dir="src/lib/domain/port"
	local matches file text base result=0
	local -A dyn_unsafe=()

	need_dir "$id" "$port_dir" || return 1

	# An outbound-port trait whose methods return `impl Future` (RPITIT) is not dyn-safe.
	while IFS= read -r file; do
		[ -n "$file" ] || continue
		while IFS= read -r trait; do
			[ -n "$trait" ] || continue
			dyn_unsafe["$trait"]=1
		done < <(sed -nE 's/^[[:space:]]*(pub(\([^)]*\))? )?trait ([A-Za-z0-9_]+).*/\3/p' "$file")
	done < <(grep -rlE 'impl Future' "$port_dir" --include='*.rs')

	if [ "${#dyn_unsafe[@]}" -eq 0 ]; then
		printf 'error: %s: found no outbound port returning impl Future under %s\n' "$id" "$port_dir" >&2
		return 1
	fi

	# sty-rust-067 extracts every `Arc<dyn Trait>` in the tree.
	matches="$(scan_json "$id" src)" || return 1

	while IFS=$'\t' read -r file text; do
		[ -n "$text" ] || continue
		base="${text#Arc<dyn }"
		base="${base%%>*}"
		base="${base%% *}"
		base="${base%%<*}"
		base="${base##*::}"
		if [ -n "${dyn_unsafe[$base]+set}" ]; then
			printf 'error: %s: %s: Arc<dyn %s> is not dyn-safe; hold a concrete adapter\n' \
				"$id" "$file" "$base" >&2
			result=1
		fi
	done < <(printf '%s\n' "$matches" | jq -r '[.file, .text] | @tsv')

	return "$result"
}

check_sty_rust_068() {
	local id="STY-RUST-068"
	local port_dir="src/lib/domain/port"
	local matches file line method receiver ret result=0

	need_dir "$id" "$port_dir" || return 1

	# sty-rust-068 extracts every repository-trait method signature; the receiver-and-return validation runs here because an ast-grep rule cannot compare a parameter to a literal or assert a bound token.
	matches="$(scan_json "$id" "$port_dir")" || return 1
	require_matches "$id" "repository method from $port_dir" "$matches" || return 1

	while IFS=$'\t' read -r file line method receiver ret; do
		[ -n "$method" ] || continue
		if [ "$receiver" != "&mut self" ]; then
			printf 'error: %s: %s:%s: %s must take &mut self (found %s)\n' \
				"$id" "$file" "$line" "$method" "${receiver:-none}" >&2
			result=1
		fi
		if ! printf '%s' "$ret" | grep -Eq 'Future.*\+[[:space:]]*Send'; then
			printf 'error: %s: %s:%s: %s must return an explicitly Send future (found %s)\n' \
				"$id" "$file" "$line" "$method" "${ret:-none}" >&2
			result=1
		fi
	done < <(printf '%s\n' "$matches" |
		jq -r '[.file, (.range.start.line|tostring), .metaVariables.single.METHOD.text, (.metaVariables.multi.PARAMS[0].text // ""), (.metaVariables.single.RET.text // "")] | @tsv')

	return "$result"
}

check_sty_rust_069() { scan_short STY-RUST-069 src; }

check_sty_rust_070() {
	local id="STY-RUST-070"
	local domain_port="src/lib/domain/port"
	local app_port="src/lib/application/port"
	local file trait type name result=0
	local -A ports=()
	local -A adapters=()
	local -A clone_structs=()
	local -A flagged=()

	if [ ! -d "$domain_port" ] || [ ! -d "$app_port" ]; then
		printf 'error: %s: missing %s or %s\n' "$id" "$domain_port" "$app_port" >&2
		return 1
	fi

	# A concrete type that implements a workspace port trait is an adapter (outbound port, unit of work, or use-case factory).
	while IFS= read -r trait; do
		[ -n "$trait" ] || continue
		ports["$trait"]=1
	done < <(grep -rhoE '^[[:space:]]*(pub(\([^)]*\))? )?trait [A-Za-z0-9_]+' \
		"$domain_port" "$app_port" --include='*.rs' | sed 's/.*trait //')

	if [ "${#ports[@]}" -eq 0 ]; then
		printf 'error: %s: found no port trait under %s or %s\n' \
			"$id" "$domain_port" "$app_port" >&2
		return 1
	fi

	# The base name of every struct implementing a port trait.
	while IFS=$'\t' read -r trait type; do
		[ -n "$type" ] || continue
		if [ -n "${ports[$trait]+set}" ]; then
			adapters["${type%%<*}"]=1
		fi
	done < <(grep -rhE '^impl ' src --include='*.rs' |
		awk '{ for (i = 1; i <= NF; i++) if ($i == "for") { print $(i-1) "\t" $(i+1) } }')

	if [ "${#adapters[@]}" -eq 0 ]; then
		printf 'error: %s: found no adapter implementing a port trait\n' "$id" >&2
		return 1
	fi

	# Every struct whose contiguous attribute block carries a `Clone` derive.
	while IFS= read -r file; do
		[ -n "$file" ] || continue
		while IFS= read -r name; do
			[ -n "$name" ] || continue
			clone_structs["$name"]=1
		done < <(awk '
			/^[[:space:]]*#\[/ {
				if ($0 ~ /derive\([^)]*Clone([^A-Za-z0-9_]|$)/) { clone = 1 }
				next
			}
			/^[[:space:]]*(pub(\([^)]*\))?[[:space:]]+)?struct[[:space:]]+[A-Za-z0-9_]+/ {
				if (clone) {
					name = $0
					sub(/^[[:space:]]*(pub(\([^)]*\))?[[:space:]]+)?struct[[:space:]]+/, "", name)
					sub(/[^A-Za-z0-9_].*$/, "", name)
					print name
				}
				clone = 0
				next
			}
			{ clone = 0 }
		' "$file")
	done < <(find src -name '*.rs' | sort)

	for name in "${!adapters[@]}"; do
		if [ -n "${clone_structs[$name]+set}" ] && [ -z "${flagged[$name]+set}" ]; then
			printf 'error: %s: adapter %s derives Clone; share it through Arc<T> instead\n' \
				"$id" "$name" >&2
			flagged["$name"]=1
			result=1
		fi
	done

	return "$result"
}

check_sty_rust_071() {
	local id="STY-RUST-071"
	local server="src/lib/app.rs"
	local matches installs install_count install_file var
	local install_line execute_line result=0

	need_file "$id" "$server" || return 1

	# sty-rust-071 extracts the `logging::setup` install call and the composition root's `LoadConfiguration` binding; the count, path and ordering logic happens here because an ast-grep rule cannot see how many call sites exist, which file they are in, or the order of two statements.
	matches="$(scan_json "$id" src)" || return 1

	# Clause A: the subscriber is installed exactly once, by the logging install call, from the composition root.
	installs="$(printf '%s\n' "$matches" |
		jq -r 'select(.metaVariables.single.VAR | not) | [.file, (.range.start.line | tostring)] | @tsv')"
	install_count="$(printf '%s\n' "$installs" | grep -c .)"
	if [ "$install_count" -ne 1 ]; then
		printf 'error: %s: the subscriber must be installed exactly once via logging::setup (found %s)\n' \
			"$id" "$install_count" >&2
		return 1
	fi
	IFS=$'\t' read -r install_file _ <<<"$installs"
	if [ "$install_file" != "$server" ]; then
		printf 'error: %s: the subscriber must be installed from %s (found in %s)\n' \
			"$id" "$server" "$install_file" >&2
		return 1
	fi

	# Clause B: the install runs after LoadConfiguration.
	var="$(printf '%s\n' "$matches" |
		jq -r --arg file "$server" \
			'select(.metaVariables.single.VAR and (.file == $file)) | .metaVariables.single.VAR.text' |
		head -n 1)"
	if [ -z "$var" ]; then
		printf 'error: %s: %s binds no LoadConfiguration use case\n' "$id" "$server" >&2
		return 1
	fi
	execute_line="$(grep -nF "${var}.execute(" "$server" | head -n 1 | cut -d: -f1)"
	install_line="$(grep -nE "^[[:space:]]*let _log_guard = setup\(" "$server" | head -n 1 | cut -d: -f1)"
	if [ -z "$execute_line" ]; then
		printf 'error: %s: %s never runs %s.execute()\n' "$id" "$server" "$var" >&2
		return 1
	fi
	if [ -z "$install_line" ] || [ "$install_line" -le "$execute_line" ]; then
		printf 'error: %s: the logging install must run after LoadConfiguration (%s.execute at line %s)\n' \
			"$id" "$var" "$execute_line" >&2
		result=1
	fi

	return "$result"
}

check_sty_rust_072() {
	local id="STY-RUST-072"
	local use_case_dir="src/lib/application/use_case"
	local matches file text root result=0
	local -A allowed=()
	local -A seen=()
	local -a allowed_crates=()
	local -a local_roots=(std core alloc crate self super)
	local use_root='^(pub[^[:space:]]*[[:space:]]+)?use[[:space:]]+(::)?([A-Za-z_][A-Za-z0-9_]*)'

	# The crates a use case may reach directly (TechnicalDesign.md § 6.6) are data: the list grows by adding a bullet there and an entry here.
	config_list "$id" allowed_crates allowed_crates || return 2
	for root in "${allowed_crates[@]}"; do
		allowed["$root"]=1
	done
	for root in "${local_roots[@]}"; do
		allowed["$root"]=1
	done

	need_dir "$id" "$use_case_dir" || return 1

	# sty-rust-072 extracts each non-test `use`; parsing the path root and comparing it against the allowed set happens here because an ast-grep rule cannot read rule_enforcer.yaml.
	matches="$(scan_json "$id" "$use_case_dir")" || return 1
	require_matches "$id" "use declaration from $use_case_dir" "$matches" || return 1

	while IFS=$'\t' read -r file text; do
		[ -n "$text" ] || continue
		if [[ $text =~ $use_root ]]; then
			root="${BASH_REMATCH[3]}"
		else
			continue
		fi
		if [ -z "${allowed[$root]+set}" ] && [ -z "${seen["$file:$root"]+set}" ]; then
			printf 'error: %s: %s: use case reaches third-party crate %s directly; go through an outbound port\n' \
				"$id" "$file" "$root" >&2
			seen["$file:$root"]=1
			result=1
		fi
	done < <(printf '%s\n' "$matches" | jq -r '[.file, .text] | @tsv')

	return "$result"
}

check_sty_rust_073() {
	local id="STY-RUST-073"
	local matches path feedback result=0
	local -A registered=()

	# The § 10.1 table is the registry of startup-only settings; parse its rows (setting, operator restart feedback) straight from the rulebook, as read_rulebook parses the rule tables. An empty parse means the registry moved, not that the rule holds, and a row that records no feedback is a setting whose restart behaviour was never decided.
	while IFS=$'\t' read -r path feedback; do
		[ -n "$path" ] || continue
		registered["$path"]=1
		if [ -z "$feedback" ]; then
			printf 'error: %s: startup-only setting %s records no operator restart feedback\n' \
				"$id" "$path" >&2
			result=1
		fi
	done < <(awk '
		function trim(s) { gsub(/^[[:space:]]+|[[:space:]]+$/, "", s); return s }

		/^##### 10\.1 Startup-only settings/ { in_registry = 1; next }
		in_registry && /^#/ { in_registry = 0 }
		in_registry && /^---/ { in_registry = 0 }
		in_registry && /^\|/ {
			n = split($0, c, "|")
			if (n < 5) next
			setting = trim(c[2]); feedback = trim(c[4])
			gsub(/`/, "", setting)
			if (setting == "Setting" || setting ~ /^-+$/) next
			if (setting !~ /^[a-z][a-z0-9_]*(\.[a-z][a-z0-9_]*)+$/) next
			printf "%s\t%s\n", setting, feedback
		}
	' "$RULEBOOK")

	if [ "${#registered[@]}" -eq 0 ]; then
		printf 'error: %s: parsed no startup-only setting from %s § 10.1\n' \
			"$id" "$RULEBOOK" >&2
		return 1
	fi

	return "$result"
}

check_sty_rust_074() {
	local id="STY-RUST-074"
	local model_dir="src/lib/domain/model"
	local output
	local -a files=()

	need_dir "$id" "$model_dir" || return 1

	mapfile -t files < <(find "$model_dir" -maxdepth 1 -name '*.rs' | sort)
	if [ "${#files[@]}" -eq 0 ]; then
		printf 'error: %s: no model files under %s\n' "$id" "$model_dir" >&2
		return 1
	fi

	# STY-RUST-074 pairs a model struct's own attributes with the inherent `impl` that declares `try_new`.
	if output="$(awk '
		function self_type(s,   t, idx) {
			t = s
			sub(/^[ \t]*impl/, "", t)
			idx = index(t, " for ")
			if (idx > 0) t = substr(t, idx + 5)
			sub(/^[ \t]+/, "", t)
			if (match(t, /^[A-Za-z_][A-Za-z0-9_]*/)) return substr(t, 1, RLENGTH)
			return ""
		}

		FNR == 1 {
			attrs = ""
			attr_depth = 0
			in_impl = 0
			impl_depth = 0
			impl_type = ""
		}

		# An attribute opens with `#[`/`#![` and may span lines until its `]`.
		attr_depth > 0 || $0 ~ /^[ \t]*#!?\[/ {
			attrs = attrs "\n" $0
			line = $0; opens = gsub(/\[/, "", line)
			line = $0; closes = gsub(/\]/, "", line)
			attr_depth += opens - closes
			if (attr_depth < 0) attr_depth = 0
			next
		}

		# Blank lines and comments do not end an attribute run.
		$0 ~ /^[ \t]*$/ || $0 ~ /^[ \t]*\/\// { next }

		$0 ~ /^[ \t]*(pub(\([^)]*\))?[ \t]+)?struct [A-Za-z_]/ {
			line = $0
			sub(/^[ \t]*(pub(\([^)]*\))?[ \t]+)?struct[ \t]+/, "", line)
			match(line, /^[A-Za-z_][A-Za-z0-9_]*/)
			name = substr(line, 1, RLENGTH)
			key = FILENAME SUBSEP name
			names[key] = name
			files_of[key] = FILENAME
			if (attrs ~ /(^|[^A-Za-z0-9_])Deserialize([^A-Za-z0-9_]|$)/) deser[key] = 1
			if (attrs ~ /serde\(try_from/) routed[key] = 1
			attrs = ""
			next
		}

		# Any other code line ends the attribute run and may open an impl.
		{
			if (!in_impl && $0 ~ /^[ \t]*impl[^A-Za-z0-9_]/) {
				in_impl = 1
				impl_depth = 0
				impl_type = self_type($0)
			}
			if (in_impl && impl_type != "" && $0 ~ /fn[ \t]+try_new[ \t]*\(/) {
				validates[FILENAME SUBSEP impl_type] = 1
			}
			line = $0; opens = gsub(/\{/, "", line)
			line = $0; closes = gsub(/\}/, "", line)
			if (in_impl) {
				impl_depth += opens - closes
				if (impl_depth <= 0) {
					in_impl = 0
					impl_depth = 0
					impl_type = ""
				}
			}
			attrs = ""
			next
		}

		END {
			bad = 0
			for (key in names) {
				if (deser[key] && !routed[key] && validates[key]) {
					printf "error: STY-RUST-074: %s: %s derives Deserialize but validates in try_new; route serde through #[serde(try_from = \"…\")] plus TryFrom\n", files_of[key], names[key]
					bad = 1
				}
			}
			exit bad
		}
	' "${files[@]}" 2>&1)"; then
		return 0
	fi

	printf '%s\n' "$output"
	return 1
}

check_sty_rust_075() { scan_short STY-RUST-075 src; }

check_sty_rust_076() {
	local id="STY-RUST-076"
	local port_dir="src/lib/domain/port"
	local matches counts file trait count methods result=0

	need_dir "$id" "$port_dir" || return 1

	# sty-rust-076 extracts each repository-port trait and its `create*` method signatures; the per-trait count happens here because an ast-grep rule cannot count matches within one trait.
	matches="$(scan_json "$id" "$port_dir")" || return 1

	counts="$(printf '%s\n' "$matches" |
		jq -r 'select(.metaVariables.single.METHOD) |
			[.file, .metaVariables.single.TRAIT.text,
			 .metaVariables.single.METHOD.text,
			 .metaVariables.single.RET.text] | @tsv' |
		awk -F'\t' '
			{
				key = $1 SUBSEP $2
				if (seen[key SUBSEP $3]++) next
				n[key]++
				agg = $4
				sub(/^.*Result</, "", agg); sub(/[,>].*$/, "", agg)
				if (n[key] > 1) list[key] = list[key] ", "
				list[key] = list[key] $3 " -> " agg
				file[key] = $1; trait[key] = $2
			}
			END {
				for (k in n) {
					if (n[k] > 1) printf "%s\t%s\t%d\t%s\n", file[k], trait[k], n[k], list[k]
				}
			}
		' | sort)"

	while IFS=$'\t' read -r file trait count methods; do
		[ -n "$trait" ] || continue
		printf 'error: %s: %s: %s spans %s aggregates (%s); split it into one <Aggregate>Repository per aggregate\n' \
			"$id" "$file" "$trait" "$count" "$methods" >&2
		result=1
	done <<<"$counts"

	return "$result"
}

check_sty_rust_077() {
	local id="STY-RUST-077"
	local matches filter field aggregate accessor result=0
	local -A accessors=()

	need_dir "$id" "src/lib/domain/port" || return 1
	need_dir "$id" "src/lib/domain/model" || return 1

	# sty-rust-077 extracts each public `*Filter` field and each aggregate accessor; the field-to-aggregate pairing happens here because an ast-grep rule cannot relate two identifiers.
	matches="$(scan_json "$id" src)" || return 1
	require_matches "$id" "filter field or aggregate accessor" "$matches" || return 1

	while IFS=$'\t' read -r aggregate accessor; do
		[ -n "$accessor" ] || continue
		accessors["${aggregate}:${accessor}"]=1
	done < <(printf '%s\n' "$matches" |
		jq -r 'select(.metaVariables.single.IMPL != null and .metaVariables.single.METHOD != null) | [.metaVariables.single.IMPL.text, .metaVariables.single.METHOD.text] | @tsv')

	while IFS=$'\t' read -r filter field; do
		[ -n "$field" ] || continue
		case "$filter" in
		*Filter) ;;
		*) continue ;;
		esac
		# A join constraint names a child field rather than an aggregate field
		# (`STY-RUST-077`'s documented exception).
		if [ "$filter" = "MusicAlbumFilter" ] && [ "$field" = "audio_id" ]; then
			continue
		fi
		if [ "$filter" = "MusicPlaylistFilter" ] && [ "$field" = "recording_id" ]; then
			continue
		fi
		aggregate="${filter%Filter}"
		if [ -z "${accessors["${aggregate}:${field}"]+set}" ]; then
			printf 'error: %s: %s: field %s is not named after a field of %s (no %s::%s())\n' \
				"$id" "$filter" "$field" "$aggregate" "$aggregate" "$field" >&2
			result=1
		fi
	done < <(printf '%s\n' "$matches" |
		jq -r 'select(.metaVariables.single.FILTER != null and .metaVariables.single.FIELD != null) | [.metaVariables.single.FILTER.text, .metaVariables.single.FIELD.text] | @tsv')

	return "$result"
}

check_sty_rust_078() {
	local id="STY-RUST-078"
	local port_dir="src/lib/domain/port"
	local matches file ret element key result=0
	local -A models=()

	need_dir "$id" "$port_dir" || return 1

	# sty-rust-078 extracts the classic `search` signature of every repository port together with the domain models each port file imports; the pairing happens here because an ast-grep rule cannot relate two identifiers.
	matches="$(scan_json "$id" "$port_dir")" || return 1
	require_matches "$id" "classic query signature from $port_dir" "$matches" || return 1

	# Domain models: every type a port file imports from the domain layer.
	while IFS=$'\t' read -r file model; do
		[ -n "$model" ] || continue
		models["${file}:${model}"]=1
	done < <(printf '%s\n' "$matches" |
		jq -r 'select(.text | startswith("use crate::domain::model::")) |
			.file as $file |
			(.text | sub("^use crate::domain::model::"; "") | sub(";$"; "") |
				sub("^.*\\{"; "") | gsub("[{}]"; "") | split(",") | .[] |
				sub("^ "; "") | sub(" $"; "") | split("::") | last) as $model |
			[$file, $model] | @tsv')

	if [ "${#models[@]}" -eq 0 ]; then
		printf 'error: %s: no port file imports a domain model\n' "$id" >&2
		return 1
	fi

	# The classic query returns the aggregate, a model the domain declares.
	while IFS=$'\t' read -r file ret; do
		[ -n "$ret" ] || continue
		element="$(printf '%s' "$ret" | sed -E 's/^(Vec|Option)<(.*)>$/\2/')"
		key="${file}:${element}"
		if [ -z "${models[$key]+set}" ]; then
			printf 'error: %s: %s: the classic query returns %s; it must return the aggregate, and the application assembles the representation\n' \
				"$id" "$file" "$ret" >&2
			result=1
		fi
	done < <(printf '%s\n' "$matches" |
		jq -r 'select(.metaVariables.single.RET) | [.file, .metaVariables.single.RET.text] | @tsv')

	return "$result"
}

check_sty_rust_079() {
	local id="STY-RUST-079"
	local handler_dir="src/lib/infrastructure/inbound/rest/handler"
	local matches file context item op result=0

	need_dir "$id" "$handler_dir" || return 1

	# sty-rust-079 extracts every endpoint-file path that reaches into a bounded context (`handler::<context>::<next>`); the pairing below decides whether `<next>` names the context's operation submodule — a fact an ast-grep rule cannot see, because it cannot read the file system.
	matches="$(scan_json "$id" --globs 'src/lib/infrastructure/inbound/rest/handler/*/*.rs' src)" || return 1

	# Flat and bare imports: `handler::<context>::<next>`.
	while IFS=$'\t' read -r file context op; do
		[ -n "$op" ] || continue
		if [ -f "${handler_dir}/${context}/${op}.rs" ]; then
			printf 'error: %s: %s imports the %s::%s operation submodule; take shared items from %s.rs and hal\n' \
				"$id" "$file" "$context" "$op" "$context" >&2
			result=1
		fi
	done < <(printf '%s\n' "$matches" |
		jq -r 'select(.metaVariables.single.OP) | [.file, .metaVariables.single.CTX.text, .metaVariables.single.OP.text] | @tsv')

	# Use-tree imports: `handler::<context>::{ <next>, ... }`.
	while IFS=$'\t' read -r file context item; do
		[ -n "$item" ] || continue
		op="${item%%[!A-Za-z0-9_]*}"
		if [ -f "${handler_dir}/${context}/${op}.rs" ]; then
			printf 'error: %s: %s imports the %s::%s operation submodule; take shared items from %s.rs and hal\n' \
				"$id" "$file" "$context" "$op" "$context" >&2
			result=1
		fi
	done < <(printf '%s\n' "$matches" |
		jq -r 'select(.metaVariables.multi.ITEMS) | .file as $file | .metaVariables.single.CTX.text as $context | .metaVariables.multi.ITEMS[] | select(.text | test("^[A-Za-z_]")) | [$file, $context, .text] | @tsv')

	return "$result"
}

check_sty_rust_080() {
	local id="STY-RUST-080"
	local rest_dir="src/lib/infrastructure/inbound/rest"
	local handler_dir="$rest_dir/handler"
	local context name entry result=0
	local -a contexts=()
	local -A allowed_rest=()
	local -A allowed_handler=()

	need_dir "$id" "$rest_dir" || return 1
	need_dir "$id" "$handler_dir" || return 1

	config_list "$id" bounded_contexts contexts || return 2

	for name in api_error.rs app_state.rs hal.rs handler.rs handler middleware.rs middleware; do
		allowed_rest["$name"]=1
	done

	allowed_handler["get_health.rs"]=1
	for context in "${contexts[@]}"; do
		allowed_handler["${context}.rs"]=1
		allowed_handler["$context"]=1
	done

	while IFS= read -r entry; do
		name="${entry##*/}"
		if [ -z "${allowed_rest[$name]+set}" ]; then
			printf 'error: %s: %s is not known REST infrastructure\n' "$id" "$entry" >&2
			result=1
		fi
	done < <(find "$rest_dir" -mindepth 1 -maxdepth 1 | sort)

	while IFS= read -r entry; do
		name="${entry##*/}"
		if [ -z "${allowed_handler[$name]+set}" ]; then
			printf 'error: %s: %s is not a known handler module or bounded-context endpoint folder\n' "$id" "$entry" >&2
			result=1
		fi
	done < <(find "$handler_dir" -mindepth 1 -maxdepth 1 | sort)

	return "$result"
}

check_sty_rust_081() {
	local id="STY-RUST-081"
	local matches rows file line name site enclosing result=0

	matches="$(scan_json "$id" src)" || return 1
	require_matches "$id" "production constant or static declaration" "$matches" || return 1

	# The extractor reports every production declaration with its site; the path test happens here because an ast-grep rule cannot read the file system. A constant's visibility is STY-RUST-084's.
	rows="$(printf '%s\n' "$matches" | jq -r '
		(.metaVariables.single.NAME.text // .metaVariables.single.STATIC.text) as $name
		| (if .metaVariables.single.STATIC then "static"
			elif .metaVariables.single.FUNCTION then "block"
			elif (.metaVariables.single.IMPLEMENTOR or .metaVariables.single.TRAIT) then "assoc"
			else "module" end) as $site
		| ((.metaVariables.single.FUNCTION.text // .metaVariables.single.IMPLEMENTOR.text // .metaVariables.single.TRAIT.text) // "-") as $enclosing
		| [.file, ((.range.start.line + 1) | tostring), $name, $site, $enclosing] | @tsv
	')" || return 1

	while IFS=$'\t' read -r file line name site enclosing; do
		[ -n "$name" ] || continue

		case "$site" in
		static)
			printf 'error: %s: %s:%s: %s is a production static; a constant is a const, and a static is legal only inside a cfg(test) function\n' \
				"$id" "$file" "$line" "$name" >&2
			result=1
			continue
			;;
		block)
			printf 'error: %s: %s:%s: %s is declared inside %s; a production constant is declared at file scope\n' \
				"$id" "$file" "$line" "$name" "$enclosing" >&2
			result=1
			continue
			;;
		assoc)
			printf 'error: %s: %s:%s: %s is an associated constant of %s; no constant belongs to an impl or a trait\n' \
				"$id" "$file" "$line" "$name" "$enclosing" >&2
			result=1
			continue
			;;
		esac

		case "$file" in
		src/bin/*)
			printf 'error: %s: %s:%s: %s is declared in a binary; src/bin consumes constants and declares none\n' \
				"$id" "$file" "$line" "$name" >&2
			result=1
			continue
			;;
		src/lib/lib.rs)
			printf 'error: %s: %s:%s: %s is declared in the crate root; only the cfg(test) test_helpers module lives there\n' \
				"$id" "$file" "$line" "$name" >&2
			result=1
			continue
			;;
		esac

		case "$file" in
		src/lib/domain.rs | src/lib/domain/* | src/lib/application/port.rs | src/lib/application/port/* | \
			src/lib/application.rs | src/lib/application/* | src/lib/infrastructure.rs | src/lib/infrastructure/*) ;;
		*)
			printf 'error: %s: %s:%s: %s is declared outside a layer file\n' \
				"$id" "$file" "$line" "$name" >&2
			result=1
			;;
		esac
	done <<<"$rows"

	return "$result"
}

check_sty_rust_082() {
	local id="STY-RUST-082"
	local matches config rows file line name value threshold target doc
	local number noun token layer layers owner group_key first_dir
	local result=0 count=0
	local -a nouns=() exempt_files=() unit_suffixes=()
	local -a group_list=() group_value_list=()
	local -A layer_set=() group_files=() group_values=() reported_layers=()

	matches="$(scan_json "$id" src)" || return 1
	require_matches "$id" "production constant declaration" "$matches" || return 1

	config="$(rule_config "$id")" || return 2
	config_list "$id" technology_nouns nouns || return 2
	config_list "$id" unit_suffixes unit_suffixes || return 2
	# The qualifier vocabulary is declared data: the naming grammar allows no qualifier outside it.
	if [ "$(jq -r '.qualifier_prefixes // [] | length' <<<"$config")" -eq 0 ]; then
		printf 'error: %s: rule_enforcer.yaml declares no qualifier_prefixes\n' "$id" >&2
		return 2
	fi
	mapfile -t exempt_files < <(jq -r '.noun_exempt_files[]?' <<<"$config")
	threshold="$(jq -r '.duplicate_threshold // empty' <<<"$config")"
	if [ -z "$threshold" ]; then
		printf 'error: %s: rule_enforcer.yaml declares no duplicate_threshold\n' "$id" >&2
		return 2
	fi

	rows="$(printf '%s\n' "$matches" | jq -r '
		[.file, ((.range.start.line + 1) | tostring), .metaVariables.single.NAME.text, .metaVariables.single.VALUE.text] | @tsv
	')" || return 1

	# One pass collects the per-name layers and the per-name-per-layer files and values; the checks below read them.
	while IFS=$'\t' read -r file line name value; do
		[ -n "$name" ] || continue
		case "$file" in
		src/lib/domain.rs | src/lib/domain/*) layer="domain" ;;
		src/lib/application/port.rs | src/lib/application/port/*) layer="application" ;;
		src/lib/application.rs | src/lib/application/*) layer="application" ;;
		src/lib/infrastructure.rs | src/lib/infrastructure/*) layer="infrastructure" ;;
		*) layer="unknown" ;;
		esac
		case " ${layer_set[$name]:-} " in
		*" $layer "*) ;;
		*) layer_set["$name"]="${layer_set[$name]:-} $layer" ;;
		esac
		group_key="${name}|${layer}"
		case $'\n'"${group_files[$group_key]:-}" in
		*$'\n'"$file"$'\n'*) ;;
		*) group_files["$group_key"]="${group_files[$group_key]:-}"$'\n'"$file" ;;
		esac
		case $'\n'"${group_values[$group_key]:-}" in
		*$'\n'"$value"$'\n'*) ;;
		*) group_values["$group_key"]="${group_values[$group_key]:-}"$'\n'"$value" ;;
		esac
	done <<<"$rows"

	while IFS=$'\t' read -r file line name value; do
		[ -n "$name" ] || continue

		# a. A technology proper noun is banned as a whole `_`-separated token in the domain layer.
		case "$file" in
		src/lib/domain.rs | src/lib/domain/*)
			case " ${exempt_files[*]} " in
			*" $file "*) ;;
			*)
				while IFS= read -r token; do
					[ -n "$token" ] || continue
					for noun in "${nouns[@]}"; do
						if [[ $token =~ ^($noun)$ ]]; then
							printf 'error: %s: %s:%s: %s names the technology %s; a domain constant names the fact, not the tool that implements it\n' \
								"$id" "$file" "$line" "$name" "$token" >&2
							result=1
						fi
					done
				done < <(printf '%s' "$name" | tr '_' '\n')
				;;
			esac
			;;
		esac

		# b. A cross-layer duplicate is never hoisted: the innermost layer owns the fact and the others import it.
		layers="$(printf '%s\n' "${layer_set[$name]:-}" | tr ' ' '\n' | sed '/^$/d' | sort -u | wc -l)"
		if [ "$layers" -gt 1 ] && [ -z "${reported_layers[$name]:-}" ]; then
			reported_layers["$name"]=1
			if [[ " ${layer_set[$name]:-} " == *" domain "* ]]; then
				owner="domain"
			else
				owner="application"
			fi
			printf 'error: %s: %s:%s: %s is declared in more than one layer; %s owns it, so every other layer imports it\n' \
				"$id" "$file" "$line" "$name" "$owner" >&2
			result=1
		fi

		# d. `_SIZE` is ambiguous and never legal, and a qualifier leads the name or is absent.
		if [[ $name =~ _SIZE$ ]]; then
			printf 'error: %s: %s:%s: %s ends in _SIZE; name the unit (%s)\n' \
				"$id" "$file" "$line" "$name" "$(printf '%s' "${unit_suffixes[*]}" | tr ' ' '/')" >&2
			result=1
		fi
		# e. A bare decimal of 10 000 or more groups with `_`; a multiple of 1024 is written as arithmetic; a numeric-as-string states the numeric value in a preceding comment.
		if [[ $value =~ ^[0-9]+$ ]]; then
			number="$value"
			count="${#number}"
			if [ "$count" -ge 5 ]; then
				printf 'error: %s: %s:%s: %s is written %s; group a value of 10 000 or more with _\n' \
					"$id" "$file" "$line" "$name" "$value" >&2
				result=1
			fi
			if [ "$number" -ge 1024 ] && [ $((number % 1024)) -eq 0 ]; then
				printf 'note: %s: %s:%s: %s is a multiple of 1024; write it as arithmetic so the unit is visible\n' \
					"$id" "$file" "$line" "$name" >&2
			fi
		fi
		if [[ $value =~ ^\"[0-9]+\"$ ]]; then
			number="$(printf '%s' "$value" | tr -cd '0-9')"
			doc="$(sed -n "1,$((line - 1))p" -- "$file" |
				awk '{ lines[NR] = $0 } END { last = NR; while (last > 0 && lines[last] !~ /^[[:space:]]*\/\//) last--; first = last; while (first > 0 && lines[first] ~ /^[[:space:]]*\/\//) first--; for (i = first + 1; i <= last; i++) print lines[i] }' |
				tr -cd '0-9')"
			case "$doc" in
			*"$number"*) ;;
			*)
				printf 'error: %s: %s:%s: %s is the numeric string %s; state the numeric value in a preceding comment\n' \
					"$id" "$file" "$line" "$name" "$value" >&2
				result=1
				;;
			esac
		fi
	done <<<"$rows"

	# c. A name declared in `duplicate_threshold` files of one layer, all agreeing on one value, is hoisted to their lowest common ancestor module file.
	for group_key in "${!group_files[@]}"; do
		name="${group_key%%|*}"
		layer="${group_key##*|}"
		mapfile -t group_list < <(printf '%s\n' "${group_files[$group_key]}" | sed '/^$/d' | sort -u)
		if [ "${#group_list[@]}" -lt "$threshold" ]; then
			continue
		fi
		mapfile -t group_value_list < <(printf '%s\n' "${group_values[$group_key]}" | sed '/^$/d' | sort -u)
		if [ "${#group_value_list[@]}" -ne 1 ]; then
			continue
		fi
		first_dir="$(dirname "${group_list[0]}")"
		target="the module file that owns the group"
		if [ -f "${first_dir}.rs" ]; then
			target="${first_dir}.rs"
		fi
		printf 'error: %s: %s is declared in %s files of %s with one value; hoist it to %s\n' \
			"$id" "$name" "${#group_list[@]}" "$layer" "$target" >&2
		result=1
	done

	return "$result"
}

check_sty_rust_083() { scan_short STY-RUST-083 src; }

check_doc_003() {
	local id="DOC-003"
	local file line result=0

	# `.artifacts/` is machine-local, git-ignored scratch: the tooling that produces it names it as a destination, while the documentation and the production source never cite it.
	while IFS= read -r file; do
		[ -n "$file" ] || continue
		[ "$file" != "$RULEBOOK" ] || continue

		while IFS=: read -r line _; do
			[ -n "$line" ] || continue
			printf 'error: %s: %s:%s: cites the untracked .artifacts/ scratch directory; cite a path the repository tracks\n' \
				"$id" "$file" "$line" >&2
			result=1
		done < <(grep -nF '.artifacts/' -- "$file")
	done < <({
		git ls-files -- 'src/**/*.rs' 'docs/**/*.md'
		git ls-files -- '*.md' | grep -v /
	} | sort -u)

	return "$result"
}

# deps_005_hook_names — every hook declared under `git-hooks.hooks`, from the block form
# (`foo = {`), a one-line or `lib.mkIf` binding, and the dotted form (`foo.enable = true;`),
# at any indentation and in either the `git-hooks.hooks = { … };` or
# `git-hooks = { hooks = { … }; };` spelling.
deps_005_hook_names() {
	local file="$1"
	awk '
		function indent(s, m) { m = match(s, /^[ \t]*/); return RLENGTH }
		BEGIN { block_indent = -1; child_indent = -1; git_indent = -1 }
		{
			line = $0
			stripped = line
			sub(/^[ \t]+/, "", stripped)
			if (stripped == "" || stripped ~ /^#/) next
			ind = indent(line)
			if (block_indent < 0) {
				if (stripped ~ /^git-hooks\.hooks[ \t]*=[ \t]*\{[ \t]*$/) { block_indent = ind; child_indent = -1; next }
				if (stripped ~ /^git-hooks[ \t]*=[ \t]*\{[ \t]*$/) { git_indent = ind; next }
				if (git_indent >= 0 && ind > git_indent && stripped ~ /^hooks[ \t]*=[ \t]*\{[ \t]*$/) { block_indent = ind; child_indent = -1; next }
				if (stripped ~ /^git-hooks\.hooks\.[A-Za-z0-9_-]+[ \t]*=/ || stripped ~ /^git-hooks\.hooks\.[A-Za-z0-9_-]+\./) {
					name = stripped
					sub(/^git-hooks\.hooks\./, "", name)
					sub(/[^A-Za-z0-9_-].*$/, "", name)
					print name
				}
				next
			}
			if (stripped ~ /^\};[ \t]*$/ && ind == block_indent) { block_indent = -1; child_indent = -1; next }
			if (child_indent < 0) child_indent = ind
			if (ind != child_indent) next
			# Any child binding names a hook, whatever its right-hand form.
			if (stripped ~ /^[A-Za-z0-9_-]+[ \t]*=/) {
				name = stripped
				sub(/[ \t]*=.*/, "", name)
				print name
				next
			}
			if (stripped ~ /^[A-Za-z0-9_-]+\./) {
				name = stripped
				sub(/\..*$/, "", name)
				print name
				next
			}
		}
	' "$file" | sort -u
}

# deps_005_hook_lines — one hook's attribute lines as `START`/`LINE` records with absolute
# line numbers. Block, one-line, `lib.mkIf` and dotted declarations are all unwrapped to the
# attribute statements, so a reformat does not hide an assertion.
deps_005_hook_lines() {
	local file="$1" wanted="$2"
	awk -v want="$wanted" '
		function indent(s, m) { m = match(s, /^[ \t]*/); return RLENGTH }
		function emit_inner(content, nr, n, parts, i, part) {
			n = split(content, parts, ";")
			for (i = 1; i <= n; i++) {
				part = parts[i]
				sub(/^[ \t]+/, "", part)
				sub(/[ \t]+$/, "", part)
				if (part != "") printf "LINE\t%d\t%s;\n", nr, part
			}
		}
		BEGIN { block_indent = -1; child_indent = -1; git_indent = -1; in_hook = 0; hook_indent = -1; started = 0 }
		{
			line = $0
			stripped = line
			sub(/^[ \t]+/, "", stripped)
			if (stripped == "" || stripped ~ /^#/) next
			ind = indent(line)
			if (in_hook) {
				printf "LINE\t%d\t%s\n", NR, line
				if (stripped ~ /^\};[ \t]*$/ && ind == hook_indent) in_hook = 0
				next
			}
			if (block_indent < 0) {
				if (stripped ~ /^git-hooks\.hooks[ \t]*=[ \t]*\{[ \t]*$/) { block_indent = ind; child_indent = -1; next }
				if (stripped ~ /^git-hooks[ \t]*=[ \t]*\{[ \t]*$/) { git_indent = ind; next }
				if (git_indent >= 0 && ind > git_indent && stripped ~ /^hooks[ \t]*=[ \t]*\{[ \t]*$/) { block_indent = ind; child_indent = -1; next }
				if (stripped ~ ("^git-hooks\\.hooks\\." want "[ \t]*=[ \t]*\\{[ \t]*$")) {
					if (!started) { printf "START\t%d\t\n", NR; started = 1 }
					in_hook = 1
					hook_indent = ind
					next
				}
				if (stripped ~ ("^git-hooks\\.hooks\\." want "[ \t]*=[ \t]*[^\\{]+\\{")) {
					if (!started) { printf "START\t%d\t\n", NR; started = 1 }
					printf "UNRESOLVED\t%d\t\n", NR
					if (stripped ~ /\};[ \t]*$/) next
					in_hook = 1
					hook_indent = ind
					next
				}
				if (stripped ~ ("^git-hooks\\.hooks\\." want "\\.")) {
					if (!started) { printf "START\t%d\t\n", NR; started = 1 }
					sub("^git-hooks\\.hooks\\." want "\\.", "", stripped)
					printf "LINE\t%d\t%s\n", NR, stripped
				}
				next
			}
			if (stripped ~ /^\};[ \t]*$/ && ind == block_indent) { block_indent = -1; child_indent = -1; next }
			if (child_indent < 0) child_indent = ind
			if (ind != child_indent) next
			if (stripped ~ ("^" want "[ \t]*=[ \t]*\\{[ \t]*$")) {
				if (!started) { printf "START\t%d\t\n", NR; started = 1 }
				in_hook = 1
				hook_indent = ind
				next
			}
			# A conditional or priority wrapper on the hook declaration is not resolved.
			if (stripped ~ ("^" want "[ \t]*=[ \t]*[^\\{]+\\{")) {
				if (!started) { printf "START\t%d\t\n", NR; started = 1 }
				printf "UNRESOLVED\t%d\t\n", NR
				if (stripped ~ /\};[ \t]*$/) next
				in_hook = 1
				hook_indent = ind
				next
			}
			# A one-line attrset: unwrap every `key = value;` inside it.
			if (stripped ~ ("^" want "[ \t]*=.*\\{.*\\}[ \t]*;[ \t]*$")) {
				if (!started) { printf "START\t%d\t\n", NR; started = 1 }
				content = stripped
				sub(/^[^{]*\{/, "", content)
				sub(/\}[ \t]*;[ \t]*$/, "", content)
				emit_inner(content, NR)
				next
			}
			if (stripped ~ ("^" want "[ \t]*=.*\\{[ \t]*$")) {
				if (!started) { printf "START\t%d\t\n", NR; started = 1 }
				in_hook = 1
				hook_indent = ind
				next
			}
			if (stripped ~ ("^" want "\\.")) {
				if (!started) { printf "START\t%d\t\n", NR; started = 1 }
				sub("^" want "\\.", "", stripped)
				printf "LINE\t%d\t%s\n", NR, stripped
				next
			}
		}
	' "$file"
}

# check_deps_005 — every hook under `git-hooks.hooks` is either inspected here or exempt
# with a verified reason; the module is enabled and installed at the pre-commit stage; every
# inspected hook selects every input that changes its verdict, keeps its filters open, and
# runs without filenames where its entry scans a corpus (DEPS-005).
check_deps_005() {
	local id="DEPS-005"
	local file="devenv.nix"
	local result=0 hook start line text files_line selector input
	local pass_filenames enabled declared types_declared types_value types_or_value exclude_types_value
	local unresolved files_unresolved enable_unresolved
	local excludes_value raw_open stages trim_value declared_hooks
	local list_key list_text value reason files_value stages_value forbidden
	local -a inspected=(
		sql
		cargo-deny
		cargo-machete
		documentation
		prettier
		yamllint
		ruff
		ruff-format
		clippy
		clippy-default-features
		build
		coverage
		rustfmt
		rule-enforcer
		bundle-licenses
		vulture
		markdownlint
		investigation
	)
	local -a inputs
	# One real path per selector alternative, so narrowing any alternative fails. The
	# configuration and manifest inputs are the rule; the linted paths guard the rest.
	local -A inputs_for=(
		["sql"]=".sqlfluff .sqlfluffignore requirements.txt migrations/20260904012828_create_credential.up.sql test/api/seed/sql/0001_reference.sql test/performance/seed/sql/0001_library_volume_galleries.sql test/system/seed/sql/0001_cover_art.sql"
		["cargo-deny"]="Cargo.toml Cargo.lock deny.toml"
		["cargo-machete"]="Cargo.toml Cargo.lock src/lib/lib.rs src/lib/app.rs"
		["documentation"]="mkdocs.yml requirements.txt docs/stylesheets/sidebar-toggle.css docs/javascripts/sidebar-toggle.js docs/development/TechnicalDesign.md docs/development/artifacts/RequirementsTraceabilityCoverage.html docs/development/artifacts/RequirementsTraceabilityCoverage.json"
		["prettier"]=".prettierrc .prettierignore test/performance/.prettierignore .editorconfig docs/development/TechnicalDesign.md AGENTS.md"
		["yamllint"]=".yamllint .github/workflows/rust.yml devenv.yaml"
		["ruff"]="pyproject.toml requirements.txt ruff.toml .ruff.toml test/api/checks.py test/util/harness.py"
		["ruff-format"]="pyproject.toml requirements.txt ruff.toml .ruff.toml test/api/checks.py test/util/harness.py"
		["clippy"]="Cargo.toml Cargo.lock clippy.toml src/lib/lib.rs src/lib/app.rs"
		["clippy-default-features"]="Cargo.toml Cargo.lock clippy.toml src/lib/lib.rs src/lib/app.rs"
		["build"]="Cargo.toml Cargo.lock src/lib/lib.rs src/lib/app.rs"
		["coverage"]="Cargo.toml Cargo.lock src/lib/lib.rs src/lib/app.rs"
		["rustfmt"]="Cargo.toml Cargo.lock rustfmt.toml .rustfmt.toml src/lib/lib.rs src/lib/app.rs"
		["rule-enforcer"]="devenv.nix sgconfig.yaml script/rule_enforcer.sh script/system.sh rule_enforcer.yaml rule/arch-001.yml .github/workflows/rust.yml Cargo.toml Cargo.lock requirements.txt pyproject.toml test/api/checks.py test/performance/main.ts test/api/scenarios.toml test/system/api.py test/system/conftest.py test/util/harness.py test/util/investigation.py .opencode/plugins/devenv-shell.ts .opencode/agents/devops.md src/lib/lib.rs src/lib/app.rs src/lib/infrastructure/outbound/file_system/default_config.yaml docs/development/TechnicalDesign.md docs/stylesheets/sidebar-toggle.css migrations/20260904012828_create_credential.up.sql AGENTS.md openspec/specs/logging/spec.md build.rs"
		["bundle-licenses"]="Cargo.toml Cargo.lock about.toml about.hbs script/generate_third_party_notices.sh"
		["vulture"]="pyproject.toml requirements.txt test/api/checks.py test/util/harness.py"
		["markdownlint"]=".markdownlint-cli2.jsonc docs/development/TechnicalDesign.md AGENTS.md"
		["investigation"]="requirements.txt script/investigation.sh openspec/specs/api/spec.md openspec/specs/logging/spec.md test/system/api.py test/system/conftest.py test/api/scenarios.toml test/util/harness.py test/util/investigation.py src/lib/lib.rs src/lib/app.rs docs/development/artifacts/RequirementsTraceabilityCoverage.html docs/development/artifacts/RequirementsTraceabilityCoverage.json"
	)
	# Hooks whose entry scans a package or corpus rather than the staged filenames, so the
	# selector must run them without passing filenames.
	local -A trigger_only=(
		["sql"]=1
		["cargo-deny"]=1
		["cargo-machete"]=1
		["documentation"]=1
		["prettier"]=1
		["yamllint"]=1
		["ruff"]=1
		["ruff-format"]=1
		["clippy"]=1
		["clippy-default-features"]=1
		["build"]=1
		["coverage"]=1
		["rustfmt"]=1
		["rule-enforcer"]=1
		["bundle-licenses"]=1
		["vulture"]=1
		["markdownlint"]=1
		["investigation"]=1
	)
	# Hooks whose module default is not `[ "file" ]`, so they must narrow `types` themselves.
	local -A need_file_types=(["prettier"]=1 ["ruff"]=1 ["ruff-format"]=1)
	# Hooks the check does not inspect, each with the reason it has no selector to verify.
	local -A exempt_for=(
		["commitizen"]="commit-msg stage; no pre-commit tree input"
		["shellcheck"]="no .shellcheckrc in the tree; the default shell type filter covers every .sh"
		["shfmt"]="no .editorconfig in the tree; the default shell type filter covers every .sh"
		["nixfmt"]="no configuration file; the default nix type filter covers every .nix"
		["ls-lint"]="no files selector; the hook matches every path"
		["taplo"]=".taplo.toml would match the default toml type"
		["betterleaks"]="no files selector; the hook matches every path"
		["hadolint"]="no .hadolint.yaml or .hadolint.yml in the tree; files covers Dockerfile*"
	)
	local -A inspected_set=()

	need_file "$id" "$file" || return 1

	for hook in "${inspected[@]}"; do
		inspected_set["$hook"]=1
	done

	# The module-level switches decide whether any hook is installed and at which stage.
	# Both the dotted spelling and a `git-hooks = { … };` attrset are read; a value the check
	# cannot resolve (a conditional, a multi-line list) fails closed.
	while IFS=$'\t' read -r line reason; do
		printf "error: %s: %s:%s: %s\n" "$id" "$file" "$line" "$reason" >&2
		result=1
	done < <(awk '
		function indent(s, m) { m = match(s, /^[ \t]*/); return RLENGTH }
		BEGIN { git_indent = -1; child_indent = -1 }
		{
			line = $0
			stripped = line
			sub(/^[ \t]+/, "", stripped)
			sub(/[ \t]+$/, "", stripped)
			if (stripped == "" || stripped ~ /^#/) next
			ind = indent(line)
			if (git_indent < 0) {
				if (stripped ~ /^git-hooks[ \t]*=[ \t]*\{[ \t]*$/) { git_indent = ind; child_indent = -1; next }
				module_switch(stripped, NR, "")
				next
			}
			if (stripped ~ /^\};[ \t]*$/ && ind == git_indent) { git_indent = -1; child_indent = -1; next }
			if (child_indent < 0) child_indent = ind
			if (ind != child_indent) next
			if (stripped ~ /^install[ \t]*=[ \t]*\{/) {
				printf "%d\tnested install attrset is unsupported; declare install.enable\n", NR
				next
			}
			module_switch(stripped, NR, "")
		}
		function module_switch(s, nr, prefix,    pattern) {
			if (s ~ /^enable[ \t]*=/) {
				if (s !~ /^enable[ \t]*=[ \t]*(lib\.mk(Force|Default)[ \t]+)?true;[ \t]*(#.*)?$/) printf "%d\t%s enable must be true or absent\n", nr, prefix
			}
			if (s ~ /^install\.enable[ \t]*=/) {
				if (s !~ /^install\.enable[ \t]*=[ \t]*(lib\.mk(Force|Default)[ \t]+)?true;[ \t]*(#.*)?$/) printf "%d\t%s install.enable must be true or absent\n", nr, prefix
			}
			if (s ~ /^default_stages[ \t]*=/) {
				if (s !~ /^default_stages[ \t]*=[ \t]*(lib\.mk(Force|Default)[ \t]+)?\[[ \t]*"pre-commit"[ \t]*\];[ \t]*(#.*)?$/) printf "%d\t%s default_stages must be [ \"pre-commit\" ] or absent\n", nr, prefix
			}
			if (s ~ /^excludes[ \t]*=/) {
				if (s !~ /^excludes[ \t]*=[ \t]*(lib\.mk(Force|Default)[ \t]+)?\[[ \t]*\];[ \t]*(#.*)?$/) printf "%d\t%s excludes must be empty or absent\n", nr, prefix
			}
			if (s ~ /^git-hooks\.enable[ \t]*=/) {
				if (s !~ /^git-hooks\.enable[ \t]*=[ \t]*(lib\.mk(Force|Default)[ \t]+)?true;[ \t]*(#.*)?$/) printf "%d\t%s git-hooks.enable must be true or absent\n", nr, prefix
			}
			if (s ~ /^git-hooks\.install\.enable[ \t]*=/) {
				if (s !~ /^git-hooks\.install\.enable[ \t]*=[ \t]*(lib\.mk(Force|Default)[ \t]+)?true;[ \t]*(#.*)?$/) printf "%d\t%s git-hooks.install.enable must be true or absent\n", nr, prefix
			}
			if (s ~ /^git-hooks\.default_stages[ \t]*=/) {
				if (s !~ /^git-hooks\.default_stages[ \t]*=[ \t]*(lib\.mk(Force|Default)[ \t]+)?\[[ \t]*"pre-commit"[ \t]*\];[ \t]*(#.*)?$/) printf "%d\t%s git-hooks.default_stages must be [ \"pre-commit\" ] or absent\n", nr, prefix
			}
			if (s ~ /^git-hooks\.excludes[ \t]*=/) {
				if (s !~ /^git-hooks\.excludes[ \t]*=[ \t]*(lib\.mk(Force|Default)[ \t]+)?\[[ \t]*\];[ \t]*(#.*)?$/) printf "%d\t%s git-hooks.excludes must be empty or absent\n", nr, prefix
			}
		}
	' "$file")

	# A parser that finds nothing must fail once, not turn every inspected hook into "not found".
	declared_hooks="$(deps_005_hook_names "$file")"
	if [ -z "$declared_hooks" ]; then
		printf "error: %s: %s: no hooks found under \`git-hooks.hooks\`\n" "$id" "$file" >&2
		return 1
	fi

	# Every declared hook must be classified, and every classified hook must be inspected.
	while IFS= read -r hook; do
		[ -n "$hook" ] || continue
		[ -n "${inspected_set[$hook]+set}" ] && continue
		[ -n "${exempt_for[$hook]+set}" ] && continue
		printf "error: %s: %s: hook \`%s\` is neither inspected nor exempt; classify it in check_deps_005\n" \
			"$id" "$file" "$hook" >&2
		result=1
	done <<<"$declared_hooks"

	for hook in "${!inputs_for[@]}"; do
		if [ -z "${inspected_set[$hook]+set}" ]; then
			printf "error: %s: %s: hook \`%s\` has inputs but is not inspected\n" \
				"$id" "$file" "$hook" >&2
			result=1
		fi
	done

	# The exemption reasons are only true while the cited files stay absent anywhere in the tree.
	while IFS= read -r path; do
		case "${path##*/}" in
		.shellcheckrc)
			printf "error: %s: %s exists; add it to the \`shellcheck\` selector and remove the exemption\n" "$id" "$path" >&2
			result=1
			;;
		.editorconfig)
			printf "error: %s: %s exists; add it to the \`shfmt\` and \`prettier\` selectors and remove the exemptions\n" "$id" "$path" >&2
			result=1
			;;
		.hadolint.yaml | .hadolint.yml)
			printf "error: %s: %s exists; add it to the \`hadolint\` selector and remove the exemption\n" "$id" "$path" >&2
			result=1
			;;
		esac
	done < <(git ls-files 2>/dev/null || true)

	# An exempt hook must still be declared and enabled, and keep the shape its reason cites.
	for hook in "${!exempt_for[@]}"; do
		declared=0
		enabled=0
		unresolved=0
		files_value=""
		stages_value=""
		forbidden=""
		while IFS=$'\t' read -r kind line text; do
			case "$kind" in
			START | LINE) declared=1 ;;
			UNRESOLVED) unresolved=1 ;;
			esac
			if [[ $text =~ ^[[:space:]]*enable[[:space:]]*=[[:space:]]*true\; ]] ||
				[[ $text =~ \.enable[[:space:]]*=[[:space:]]*true\; ]]; then
				enabled=1
			fi
			if [[ $text =~ ^[[:space:]]*files[[:space:]]*=[[:space:]]*\"(.*)\"\; ]]; then
				files_value="${BASH_REMATCH[1]}"
			fi
			if [[ $text =~ ^[[:space:]]*stages[[:space:]]*=[[:space:]]*(.*)\; ]]; then
				stages_value="${BASH_REMATCH[1]}"
			fi
			if [[ $text =~ ^[[:space:]]*(types|types_or|exclude_types|excludes)[[:space:]]*= ]]; then
				forbidden="$text"
			fi
			if [[ $text =~ ^[[:space:]]*raw[[:space:]]*=[[:space:]]*\{[[:space:]]*\}[[:space:]]*\; ]]; then
				:
			elif [[ $text =~ ^[[:space:]]*raw[[:space:]]*= ]] || [[ $text =~ ^[[:space:]]*raw\. ]]; then
				forbidden="$text"
			fi
		done < <(deps_005_hook_lines "$file" "$hook")

		if [ "$declared" -ne 1 ]; then
			printf "error: %s: %s: exempt hook \`%s\` is not declared\n" "$id" "$file" "$hook" >&2
			result=1
		elif [ "$enabled" -ne 1 ]; then
			printf "error: %s: %s: exempt hook \`%s\` must set \`enable = true\`\n" "$id" "$file" "$hook" >&2
			result=1
		fi
		if [ "$unresolved" -ne 0 ]; then
			printf "error: %s: %s: exempt hook \`%s\` is declared with a conditional or priority wrapper the check cannot resolve\n" \
				"$id" "$file" "$hook" >&2
			result=1
		fi
		if [ -n "$forbidden" ]; then
			printf "error: %s: %s: exempt hook \`%s\` must keep its default filters\n" \
				"$id" "$file" "$hook" >&2
			result=1
		fi
		case "$hook" in
		hadolint)
			if [ -n "$files_value" ]; then
				files_value="${files_value//\\\\/\\}"
				for input in Dockerfile Dockerfile.dev; do
					if ! printf '%s\n' "$input" | grep -Eq -- "$files_value"; then
						printf "error: %s: %s: exempt hook \`hadolint\` does not select \`%s\`\n" \
							"$id" "$file" "$input" >&2
						result=1
					fi
				done
			fi
			;;
		commitizen)
			if [ -n "$stages_value" ]; then
				trim_value="${stages_value//[[:space:]]/}"
				if [ "$trim_value" != '["commit-msg"]' ]; then
					printf "error: %s: %s: exempt hook \`commitizen\` must stay on the commit-msg stage\n" \
						"$id" "$file" >&2
					result=1
				fi
			fi
			;;
		*)
			if [ -n "$files_value" ]; then
				printf "error: %s: %s: exempt hook \`%s\` must not declare \`files\`\n" \
					"$id" "$file" "$hook" >&2
				result=1
			fi
			if [ -n "$stages_value" ]; then
				printf "error: %s: %s: exempt hook \`%s\` must not declare \`stages\`\n" \
					"$id" "$file" "$hook" >&2
				result=1
			fi
			;;
		esac
	done

	for hook in "${inspected[@]}"; do
		start=""
		files_line=""
		selector=""
		pass_filenames=""
		enabled=0
		unresolved=0
		files_unresolved=0
		enable_unresolved=0
		types_declared=0
		types_value=""
		types_or_value=""
		exclude_types_value=""
		excludes_value=""
		raw_open=0
		stages=""
		list_key=""
		list_text=""
		# Slice this hook's declaration out of `git-hooks.hooks`, keeping absolute line numbers.
		while IFS=$'\t' read -r kind line text; do
			case "$kind" in
			START) start="$line" ;;
			UNRESOLVED) unresolved=1 ;;
			LINE)
				# Fold a list that opens on one line and closes on a later one.
				if [ -n "$list_key" ]; then
					list_text="$list_text $text"
					if [[ $list_text =~ \[(.*)\][[:space:]]*\; ]]; then
						value="${BASH_REMATCH[1]}"
						case "$list_key" in
						types) types_declared=1 && types_value="$value" ;;
						types_or) types_or_value="$value" ;;
						exclude_types) exclude_types_value="$value" ;;
						excludes) excludes_value="$value" ;;
						stages) stages="$value" ;;
						esac
						list_key=""
					fi
					continue
				fi
				if [[ $text =~ ^[[:space:]]*(types|types_or|exclude_types|excludes|stages)[[:space:]]*=[[:space:]]*\[(.*)\][[:space:]]*\; ]]; then
					list_key="${BASH_REMATCH[1]}"
					value="${BASH_REMATCH[2]}"
					case "$list_key" in
					types) types_declared=1 && types_value="$value" ;;
					types_or) types_or_value="$value" ;;
					exclude_types) exclude_types_value="$value" ;;
					excludes) excludes_value="$value" ;;
					stages) stages="$value" ;;
					esac
					list_key=""
					continue
				fi
				if [[ $text =~ ^[[:space:]]*(types|types_or|exclude_types|excludes|stages)[[:space:]]*=[[:space:]]*\[ ]]; then
					list_key="${BASH_REMATCH[1]}"
					list_text="$text"
					continue
				fi
				if [[ $text =~ ^[[:space:]]*(types|types_or|exclude_types|excludes|stages)[[:space:]]*= ]]; then
					# A non-list expression cannot be proven open; treat it as narrowing.
					case "${BASH_REMATCH[1]}" in
					types) types_declared=1 && types_value="__EXPRESSION__" ;;
					types_or) types_or_value="__EXPRESSION__" ;;
					exclude_types) exclude_types_value="__EXPRESSION__" ;;
					excludes) excludes_value="__EXPRESSION__" ;;
					stages) stages="__EXPRESSION__" ;;
					esac
					continue
				fi
				if [[ $text =~ ^[[:space:]]*files[[:space:]]*=[[:space:]]*\"(.*)\"\;[[:space:]]*$ ]]; then
					files_line="$line"
					selector="${BASH_REMATCH[1]}"
				elif [[ $text =~ ^[[:space:]]*files[[:space:]]*= ]]; then
					files_line="$line"
					files_unresolved=1
				elif [[ $text =~ ^[[:space:]]*pass_filenames[[:space:]]*=[[:space:]]*(true|false)\; ]]; then
					pass_filenames="${BASH_REMATCH[1]}"
				elif [[ $text =~ ^[[:space:]]*pass_filenames[[:space:]]*= ]]; then
					pass_filenames="__EXPRESSION__"
				elif [[ $text =~ ^[[:space:]]*raw[[:space:]]*=[[:space:]]*\{[[:space:]]*\}[[:space:]]*\;[[:space:]]*$ ]]; then
					:
				elif [[ $text =~ ^[[:space:]]*raw[[:space:]]*= ]] || [[ $text =~ ^[[:space:]]*raw\. ]]; then
					raw_open=1
				elif [[ $text =~ ^[[:space:]]*enable[[:space:]]*=[[:space:]]*true\; ]]; then
					enabled=1
				elif [[ $text =~ ^[[:space:]]*enable[[:space:]]*=[[:space:]]*false\; ]]; then
					enabled=0
				elif [[ $text =~ ^[[:space:]]*enable[[:space:]]*= ]]; then
					enable_unresolved=1
				fi
				;;
			esac
		done < <(deps_005_hook_lines "$file" "$hook")

		if [ -n "$list_key" ]; then
			printf "error: %s: %s:%s: hook \`%s\` opens a list that never closes\n" \
				"$id" "$file" "$start" "$hook" >&2
			result=1
		fi

		if [ "$unresolved" -ne 0 ] || [ "$enable_unresolved" -ne 0 ]; then
			printf "error: %s: %s:%s: hook \`%s\` is declared with a conditional or priority wrapper the check cannot resolve\n" \
				"$id" "$file" "$start" "$hook" >&2
			result=1
			continue
		fi

		if [ "$files_unresolved" -ne 0 ]; then
			printf "error: %s: %s:%s: hook \`%s\` declares \`files\` in a shape the check cannot resolve\n" \
				"$id" "$file" "$files_line" "$hook" >&2
			result=1
			continue
		fi

		if [ -z "$start" ]; then
			printf "error: %s: %s: hook \`%s\` not found\n" "$id" "$file" "$hook" >&2
			result=1
			continue
		fi

		if [ "$enabled" -ne 1 ]; then
			printf "error: %s: %s:%s: hook \`%s\` must set \`enable = true\`\n" \
				"$id" "$file" "$start" "$hook" >&2
			result=1
		fi

		trim_value="${excludes_value//[[:space:]]/}"
		if [ -n "$trim_value" ]; then
			printf "error: %s: %s:%s: hook \`%s\` must not set \`excludes\`\n" \
				"$id" "$file" "$start" "$hook" >&2
			result=1
		fi

		if [ "$raw_open" -ne 0 ]; then
			printf "error: %s: %s:%s: hook \`%s\` must not set a non-empty \`raw\`\n" \
				"$id" "$file" "$start" "$hook" >&2
			result=1
		fi

		trim_value="${stages//[[:space:]]/}"
		if [ -n "$trim_value" ] && [[ $trim_value != *'"pre-commit"'* ]]; then
			printf "error: %s: %s:%s: hook \`%s\` must run at the \`pre-commit\` stage\n" \
				"$id" "$file" "$start" "$hook" >&2
			result=1
		fi

		if [ -z "$files_line" ]; then
			printf "error: %s: %s:%s: hook \`%s\` declares no \`files\` selector\n" \
				"$id" "$file" "$start" "$hook" >&2
			result=1
		else
			# `files` is a regex; unescape the Nix string's doubled backslashes before matching.
			selector="${selector//\\\\/\\}"
			read -r -a inputs <<<"${inputs_for[$hook]:-}"
			if [ "${#inputs[@]}" -eq 0 ]; then
				printf "error: %s: %s:%s: hook \`%s\` declares no inputs to inspect\n" \
					"$id" "$file" "$start" "$hook" >&2
				result=1
			fi
			for input in "${inputs[@]}"; do
				if ! printf '%s\n' "$input" | grep -Eq -- "$selector"; then
					printf "error: %s: %s:%s: hook \`%s\` does not select \`%s\`\n" \
						"$id" "$file" "$files_line" "$hook" "$input" >&2
					result=1
				fi
			done
		fi

		trim_value="${types_or_value//[[:space:]]/}"
		if [ -n "$trim_value" ]; then
			printf "error: %s: %s:%s: hook \`%s\` must not set \`types_or\`\n" \
				"$id" "$file" "$start" "$hook" >&2
			result=1
		fi

		trim_value="${exclude_types_value//[[:space:]]/}"
		if [ -n "$trim_value" ]; then
			printf "error: %s: %s:%s: hook \`%s\` must not set \`exclude_types\`\n" \
				"$id" "$file" "$start" "$hook" >&2
			result=1
		fi

		trim_value="${types_value//[[:space:]]/}"
		if [ -n "${need_file_types[$hook]+set}" ]; then
			if [ "$types_declared" -ne 1 ] || [ "$trim_value" != '"file"' ]; then
				printf "error: %s: %s:%s: hook \`%s\` must set \`types = [ \"file\" ]\`\n" \
					"$id" "$file" "$start" "$hook" >&2
				result=1
			fi
		elif [ "$types_declared" -eq 1 ] && [ "$trim_value" != '"file"' ]; then
			printf "error: %s: %s:%s: hook \`%s\` must set \`types = [ \"file\" ]\` or omit it\n" \
				"$id" "$file" "$start" "$hook" >&2
			result=1
		fi

		if [ -n "${trigger_only[$hook]+set}" ] && [ "$pass_filenames" != "false" ]; then
			printf "error: %s: %s:%s: hook \`%s\` must set \`pass_filenames = false\`\n" \
				"$id" "$file" "$start" "$hook" >&2
			result=1
		fi
	done

	return "$result"
}

# check_doc_005 — every business use case entry in the catalog follows the entry format of § 5 (DOC-005).
check_doc_005() {
	local id="DOC-005"
	local catalog="docs/development/UseCases.md"
	local kind seq num line hline heading rank idx=0 i last=0
	local lower_title
	local result=0
	local -a required=(
		"Description"
		"Primary actor"
		"Parameters"
		"Pre condition(s)"
		"Trigger"
		"Happy path"
		"Post condition(s)"
	)
	local -A order=()
	local -A seen=()
	local -A entry_seq=()
	local -A entry_line=()
	local -A entry_headings=()
	local -A entry_count=()

	need_file "$id" "$catalog" || return 1

	for rank in "${!required[@]}"; do
		order["${required[$rank]}"]=$((rank + 1))
	done

	# Each `UC-<seq> - <Name>` entry and each field heading under it, one `E`/`H` record per line.
	while IFS=$'\t' read -r kind seq line hline; do
		case "$kind" in
		E)
			idx=$((idx + 1))
			entry_seq["$idx"]="$seq"
			entry_line["$idx"]="$line"
			lower_title="${hline,,}"
			if [[ $lower_title =~ (^|[^[:alnum:]_])(and|or)([^[:alnum:]_]|$) ]]; then
				printf 'error: %s: %s:%s: UC-%s is named "%s"; a name joined by "and" or "or" describes more than one capability — split it, or name the shared capability\n' \
					"$id" "$catalog" "$line" "$seq" "$hline" >&2
				result=1
			fi
			;;
		H)
			[ "$idx" -gt 0 ] || continue
			entry_headings["$idx"]+="$line"$'\t'"$hline"$'\n'
			;;
		esac
	done < <(awk '
		function trim(s) { gsub(/^[[:space:]]+|[[:space:]]+$/, "", s); return s }
		function hashes(s, n) { n = 0; while (substr(s, n + 1, 1) == "#") n++; return n }

		{ lvl = hashes($0) }

		/^(###|####) UC-[0-9]+ - / {
			seq = $0
			sub(/^#+ UC-/, "", seq); sub(/ - .*$/, "", seq)
			name = $0
			sub(/^#+ UC-[0-9]+ - /, "", name)
			printf "E\t%s\t%d\t%s\n", seq, NR, trim(name)
			entry_level = lvl
			in_entry = 1
			next
		}

		in_entry && /^#/ && lvl <= entry_level { in_entry = 0 }

		in_entry && /^#/ && lvl == entry_level + 1 {
			printf "H\t%s\t%d\t%s\n", seq, NR, trim(substr($0, lvl + 2))
			next
		}
	' "$catalog")

	if [ "$idx" -eq 0 ]; then
		printf 'error: %s: parsed no use case entry from %s\n' "$id" "$catalog" >&2
		return 1
	fi

	# The catalog holds each identifier UC-001...UC-0NN exactly once.
	for ((i = 1; i <= idx; i++)); do
		seq="${entry_seq[$i]}"
		line="${entry_line[$i]}"
		num=$((10#$seq))
		if [ "$seq" != "$(printf '%03d' "$num")" ]; then
			printf 'error: %s: %s:%s: use case id UC-%s is not written UC-%s; number entries UC-001, UC-002, …\n' \
				"$id" "$catalog" "$line" "$seq" "$(printf '%03d' "$num")" >&2
			result=1
		fi
		if [ "$num" -lt 1 ] || [ "$num" -gt "$idx" ]; then
			printf 'error: %s: %s:%s: use case UC-%s is outside UC-001…UC-%03d; the catalog holds each identifier exactly once\n' \
				"$id" "$catalog" "$line" "$seq" "$idx" >&2
			result=1
			continue
		fi
		entry_count["$num"]=$((${entry_count[$num]:-0} + 1))
	done

	for ((i = 1; i <= idx; i++)); do
		if [ "${entry_count[$i]:-0}" -eq 0 ]; then
			printf 'error: %s: %s: use case UC-%03d is missing; the catalog holds each identifier exactly once\n' \
				"$id" "$catalog" "$i" >&2
			result=1
		elif [ "${entry_count[$i]:-0}" -gt 1 ]; then
			printf 'error: %s: %s: use case UC-%03d appears %s times; the catalog holds each identifier exactly once\n' \
				"$id" "$catalog" "$i" "${entry_count[$i]}" >&2
			result=1
		fi
	done

	# Each entry carries the required field headings in the documented order and none carries a removed heading.
	for ((i = 1; i <= idx; i++)); do
		seq="${entry_seq[$i]}"
		line="${entry_line[$i]}"
		last=0
		seen=()

		while IFS=$'\t' read -r hline heading; do
			[ -n "$heading" ] || continue
			case "$heading" in
			"Application use case(s)" | "Business rules" | "Secondary actor (optional)" | "Secondary actor" | "Bounded context(s)")
				printf 'error: %s: %s:%s: UC-%s carries the removed "#### %s" heading; the entry format (TechnicalDesign.md § 5) has no such field\n' \
					"$id" "$catalog" "$hline" "$seq" "$heading" >&2
				result=1
				continue
				;;
			esac
			if [ -n "${order[$heading]+set}" ]; then
				seen["$heading"]=1
				rank="${order[$heading]}"
				if [ "$rank" -le "$last" ]; then
					printf 'error: %s: %s:%s: "### %s" is out of order in UC-%s; the entry format (TechnicalDesign.md § 5) fixes the field order\n' \
						"$id" "$catalog" "$hline" "$heading" "$seq" >&2
					result=1
				else
					last="$rank"
				fi
			fi
		done < <(printf '%s' "${entry_headings[$i]:-}")

		for heading in "${required[@]}"; do
			if [ -z "${seen[$heading]+set}" ]; then
				printf 'error: %s: %s:%s: UC-%s is missing the required field heading "#### %s" (TechnicalDesign.md § 5)\n' \
					"$id" "$catalog" "$line" "$seq" "$heading" >&2
				result=1
			fi
		done
	done

	return "$result"
}

# check_doc_007 — a business use case entry states intent and outcome in business terms (DOC-007).
check_doc_007() {
	local id="DOC-007"
	local catalog="docs/development/UseCases.md"
	local line seq text lower word pattern result=0
	# DOC-007 fixes this vocabulary in TechnicalDesign.md § 5, so the data lives next to its check rather than in the edit-locked rule_enforcer.yaml.
	local -a deny_words=(
		# storage and transaction mechanism
		"schema"
		"cascade"
		"datastore"
		"database"
		"table"
		"row"
		"column"
		"transaction"
		"migration"
		# concurrency
		"thread"
		"race"
		# implementation layer
		"server"
		"client"
		"endpoint"
		"handler"
		"adapter"
		"repository"
		"cache"
		# wire contract
		"payload"
		"json"
		"hal"
		"request body"
		"query parameter"
	)
	local -a deny_patterns=(
		# HTTP method and route: a method before a path, or a bare route path.
		'(^|[^[:alnum:]_])(GET|POST|PUT|PATCH|DELETE|HEAD|OPTIONS|TRACE|CONNECT)[[:space:]]+/'
		'(^|[^[:alnum:]_])/api/'
		# Response status: the codes the handler declarations publish.
		'(^|[^[:alnum:]_])(200|201|204|400|401|403|404|405|409|410|413|415|422|429|500)([^[:alnum:]_]|$)'
		'(^|[^[:alnum:]_])[45][xX]{2}([^[:alnum:]_]|$)'
		'(^|[^[:alnum:]_])status[[:space:]]+code([^[:alnum:]_]|$)'
		# HTTP reason phrases that are never business prose.
		'(^|[^[:alnum:]_])(Bad Request|Method Not Allowed|Unsupported Media Type|Payload Too Large|Too Many Requests|Unprocessable Content|Internal Server Error)([^[:alnum:]_]|$)'
		# A field name in the codebase's snake_case form: `track_index`, `last_modified_at`, `recording_id`.
		'(^|[^[:alnum:]_])[a-z][a-z0-9]*(_[a-z0-9]+)+([^[:alnum:]_]|$)'
		# Representation media type and HAL mechanics.
		'application/(hal\+)?json'
		'(^|[^[:alnum:]_])_links([^[:alnum:]_]|$)'
		'(^|[^[:alnum:]_])_embedded([^[:alnum:]_]|$)'
	)

	need_file "$id" "$catalog" || return 1

	# Each narrative line of each entry, one `line<TAB>seq<TAB>text` record.
	while IFS=$'\t' read -r line seq text; do
		[ -n "$line" ] || continue

		if [[ $text == *'`'* ]]; then
			printf 'error: %s: %s:%s: UC-%s states a narrative field with an inline code span; the entry stays in business prose (DOC-007)\n' \
				"$id" "$catalog" "$line" "$seq" >&2
			result=1
		fi

		lower="${text,,}"
		for word in "${deny_words[@]}"; do
			if [[ $lower =~ (^|[^[:alnum:]_])${word}([^[:alnum:]_]|$) ]]; then
				printf 'error: %s: %s:%s: UC-%s names the technical term "%s" in a narrative field; state the business intent instead (DOC-007)\n' \
					"$id" "$catalog" "$line" "$seq" "$word" >&2
				result=1
			fi
		done

		for pattern in "${deny_patterns[@]}"; do
			if [[ $text =~ $pattern ]]; then
				printf 'error: %s: %s:%s: UC-%s names a wire or implementation detail ("%s") in a narrative field; that detail belongs to the API section (DOC-007)\n' \
					"$id" "$catalog" "$line" "$seq" "${BASH_REMATCH[0]}" >&2
				result=1
			fi
		done
	done < <(awk '
		function hashes(s, n) { n = 0; while (substr(s, n + 1, 1) == "#") n++; return n }

		/^(###|####) UC-[0-9]+ - / {
			seq = $0
			sub(/^#+ UC-/, "", seq); sub(/ - .*$/, "", seq)
			entry_level = hashes($0)
			in_entry = 1
			next
		}

		in_entry && /^#/ && hashes($0) <= entry_level { in_entry = 0; next }

		in_entry && /^#/ && hashes($0) == entry_level + 1 { next }

		in_entry && length($0) {
			printf "%d\t%s\t%s\n", NR, seq, $0
		}
	' "$catalog")

	return "$result"
}

# check_doc_008 — the use-case diagrams (DOC-008).
check_doc_008() {
	local id="DOC-008"
	local catalog="docs/development/UseCases.md"
	local kind section lineno text
	local ctx uc actor pkg label result=0
	local actor_list
	local -a contexts=("Identity" "User" "Library" "Configuration" "Asset")
	local -a actors=("Standard User" "Admin" "Root Admin")
	local -a labels=()
	local -A packages=()
	local -A has_children=()
	local -A block=()
	local -A block_line=()
	local -A catalog_ucs=()
	local -A uc_seen=()

	need_file "$id" "$catalog" || return 1

	actor_list="$(printf '%s, ' "${actors[@]}")"
	actor_list="${actor_list%, }"

	# Every `##`/`###` section heading and every line of the `puml` fences under it, one record per line; the master diagram is keyed `PREAMBLE`.
	while IFS=$'\t' read -r kind section lineno text; do
		case "$kind" in
		S)
			block_line["$section"]="$lineno"
			;;
		B)
			block["$section"]+="$text"$'\n'
			;;
		L)
			labels+=("$lineno"$'\t'"$text")
			;;
		esac
	done < <(awk '
		/^```puml[[:space:]]*$/ { in_puml = 1; next }
		/^```[[:space:]]*$/ { if (in_puml) { in_puml = 0; next } }
		!in_puml && /^(##|###) / {
			if ($0 ~ /^#+ UC-[0-9]+ - /) next
			line = $0
			sub(/^#+ /, "", line)
			section = line
			printf "S\t%s\t%d\n", section, NR
			next
		}
		in_puml && /^[[:space:]]*usecase[[:space:]]+"/ {
			label = $0
			sub(/^[[:space:]]*usecase[[:space:]]+"/, "", label)
			sub(/".*$/, "", label)
			printf "L\t%s\t%d\t%s\n", (section == "" ? "PREAMBLE" : section), NR, label
		}
		in_puml {
			printf "B\t%s\t%d\t%s\n", (section == "" ? "PREAMBLE" : section), NR, $0
		}
	' "$catalog")

	# The preamble carries the master diagram: it is the package registry, and it carries no use case.
	if [ -z "${block[PREAMBLE]+set}" ]; then
		printf 'error: %s: %s: the preamble carries no master puml diagram\n' "$id" "$catalog" >&2
		result=1
	else
		while IFS= read -r pkg; do
			[ -n "$pkg" ] || continue
			packages["$pkg"]=1
		done < <(printf '%s' "${block[PREAMBLE]}" |
			sed -nE 's/^[[:space:]]*package[[:space:]]+"([^"]+)".*/\1/p')

		# The nesting the master declares: a package declared inside another is its sub-package, and the parent groups it in place of a diagram of its own.
		while IFS=$'\t' read -r pkg parent; do
			[ -n "$pkg" ] || continue
			[ -n "$parent" ] && has_children["$parent"]=1
		done < <(printf '%s' "${block[PREAMBLE]}" | awk '
			function trim(s) { gsub(/^[[:space:]]+|[[:space:]]+$/, "", s); return s }

			{
				line = $0
				tok = ""
				if (match(line, /package[[:space:]]+"[^"]+"/)) {
					tok = substr(line, RSTART, RLENGTH)
					sub(/^package[[:space:]]+"/, "", tok)
					sub(/"$/, "", tok)
					printf "%s\t%s\n", tok, (depth >= 1 ? stack[depth] : "")
				}
				opens = gsub(/\{/, "{", line)
				closes = gsub(/\}/, "}", line)
				if (opens > 0) {
					depth += opens
					stack[depth] = tok
				}
				if (closes > 0) {
					depth -= closes
					if (depth < 0) depth = 0
				}
			}
		')

		if [ "${#packages[@]}" -eq 0 ]; then
			printf 'error: %s: %s: the master diagram declares no package\n' "$id" "$catalog" >&2
			result=1
		fi
		for ctx in "${contexts[@]}"; do
			if [ -z "${packages[$ctx]+set}" ]; then
				printf 'error: %s: %s: the master diagram does not declare package "%s"\n' "$id" "$catalog" "$ctx" >&2
				result=1
			fi
		done
		if printf '%s' "${block[PREAMBLE]}" | grep -Eq 'UC-[0-9]{3}'; then
			printf 'error: %s: %s: the master diagram declares a use case; it declares the packages only\n' "$id" "$catalog" >&2
			result=1
		fi
	fi

	# Every section is a package the master declares.
	for section in "${!block_line[@]}"; do
		if [ -z "${packages[$section]+set}" ]; then
			printf 'error: %s: %s:%s: section "%s" is not a package the master declares; declare it in the master diagram first\n' \
				"$id" "$catalog" "${block_line[$section]}" "$section" >&2
			result=1
			continue
		fi
		if [ -z "${block[$section]+set}" ]; then
			if [ -n "${has_children[$section]+set}" ]; then
				continue
			fi
			printf 'error: %s: %s:%s: "%s" carries no puml diagram; a package that groups sub-packages carries none, every other package carries one\n' \
				"$id" "$catalog" "${block_line[$section]}" "$section" >&2
			result=1
			continue
		fi
		if ! printf '%s' "${block[$section]}" |
			grep -Eq "^[[:space:]]*package[[:space:]]+\"${section}\"([[:space:]]|$)"; then
			printf 'error: %s: %s:%s: the diagram under "%s" does not declare package "%s"\n' \
				"$id" "$catalog" "${block_line[$section]}" "$section" "$section" >&2
			result=1
		fi
	done

	# Every package the master declares has a section with its diagram.
	for pkg in "${!packages[@]}"; do
		if [ -z "${block_line[$pkg]+set}" ]; then
			printf 'error: %s: %s: the master declares package "%s" but no section carries its diagram\n' \
				"$id" "$catalog" "$pkg" >&2
			result=1
		fi
	done

	# Every use case node is labelled `<ID> - <name>`.
	for label in "${labels[@]}"; do
		lineno="${label%%$'\t'*}"
		text="${label#*$'\t'}"
		case "$text" in
		UC-[0-9][0-9][0-9]\ -\ *) ;;
		*)
			printf 'error: %s: %s:%s: the use case node "%s" is not labelled "UC-<seq> - <name>"\n' \
				"$id" "$catalog" "$lineno" "$text" >&2
			result=1
			;;
		esac
	done

	# The catalog's use cases, and the use cases each diagram declares.
	while IFS= read -r uc; do
		[ -n "$uc" ] || continue
		catalog_ucs["$uc"]=1
	done < <(sed -nE 's/^(###|####) (UC-[0-9]{3}) - .*$/\2/p' "$catalog")

	for section in "${!block[@]}"; do
		[ "$section" = "PREAMBLE" ] && continue
		while IFS= read -r uc; do
			[ -n "$uc" ] || continue
			if [ -z "${catalog_ucs[$uc]+set}" ]; then
				printf 'error: %s: %s:%s: the diagram under "%s" names %s, which is not a catalogued use case\n' \
					"$id" "$catalog" "${block_line[$section]}" "$section" "$uc" >&2
				result=1
				continue
			fi
			uc_seen["$uc"]=$((uc_seen["$uc"] + 1))
		done < <(printf '%s' "${block[$section]}" | grep -oE 'UC-[0-9]{3}' | sort -u)
	done

	for uc in "${!catalog_ucs[@]}"; do
		if [ "${uc_seen[$uc]:-0}" -eq 0 ]; then
			printf 'error: %s: %s: use case %s appears in no diagram; add it to the diagram of the section that holds it\n' \
				"$id" "$catalog" "$uc" >&2
			result=1
		elif [ "${uc_seen[$uc]:-0}" -gt 1 ]; then
			printf 'error: %s: %s: use case %s appears in %s diagrams; a use case appears in exactly one\n' \
				"$id" "$catalog" "$uc" "${uc_seen[$uc]}" >&2
			result=1
		fi
	done

	# Only the Glossary actors are declared.
	while IFS=$'\t' read -r lineno actor; do
		[ -n "$actor" ] || continue
		if ! printf '%s\n' "${actors[@]}" | grep -Fxq -- "$actor"; then
			printf 'error: %s: %s:%s: the diagram declares the actor "%s"; the diagrams use the Glossary actors only (%s)\n' \
				"$id" "$catalog" "$lineno" "$actor" "$actor_list" >&2
			result=1
		fi
	done < <(awk '
		/^```puml[[:space:]]*$/ { in_puml = 1; next }
		/^```[[:space:]]*$/ { if (in_puml) { in_puml = 0; next } }
		in_puml && /^[[:space:]]*actor[[:space:]]+"/ {
			line = $0
			sub(/^[[:space:]]*actor[[:space:]]+"/, "", line)
			sub(/".*$/, "", line)
			printf "%d\t%s\n", NR, line
		}
	' "$catalog")

	return "$result"
}

check_sty_sql_004() {
	local id="STY-SQL-004"
	local migrations_dir="migrations"
	local parse file ident text result=0

	need_dir "$id" "$migrations_dir" || return 1

	# sqlfluff parses the migrations with the SQLite dialect and classifies every identifier as a `naked_identifier` or `quoted_identifier` segment; the character-set test happens here because no ast-grep rule sees SQL and no linter rule enforces the set (sqlfluff RF05 allows `A-Z` and non-ASCII alphanumerics).
	parse="$(sqlfluff parse --dialect sqlite --format json "$migrations_dir" 2>/dev/null)"
	if ! printf '%s' "$parse" | jq -e . >/dev/null 2>&1; then
		printf 'error: %s: sqlfluff produced no parse of %s\n' "$id" "$migrations_dir" >&2
		return 2
	fi

	# Every identifier segment, keyed by the file that holds it.
	while IFS=$'\t' read -r file ident; do
		[ -n "$ident" ] || continue
		if [[ ! $ident =~ ^[a-z0-9_]+$ ]]; then
			printf 'error: %s: %s: identifier %s uses characters outside [a-z0-9_]\n' \
				"$id" "$file" "$ident" >&2
			result=1
		fi
	done < <(printf '%s\n' "$parse" | jq -r '
		.[] | .filepath as $f |
		(.segments | .. | objects | to_entries[] |
		 select(.key == "naked_identifier" or .key == "quoted_identifier") |
		 [$f, (.value | tostring
			| gsub("^\"|\"$"; "") | gsub("^`|`$"; "") | gsub("^\\[|\\]$"; ""))] | @tsv)')

	# An unparsable section hides its identifiers: the dialect tokenises `user$data` as `user` plus `$data`.
	while IFS=$'\t' read -r file text; do
		[ -n "$text" ] || continue
		printf 'error: %s: %s: unparsable SQL section: %s\n' "$id" "$file" "$text" >&2
		result=1
	done < <(printf '%s\n' "$parse" | jq -r '
		.[] | .filepath as $f |
		(.segments | .. | objects | to_entries[] |
		 select(.key == "unparsable") |
		 [$f, ((.value | tostring) | gsub("\\s+"; " ") | .[0:80])] | @tsv)')

	return "$result"
}

check_sty_sql_005() {
	local id="STY-SQL-005"
	local migrations_dir="migrations"
	local file statement list value found=0 result=0

	need_dir "$id" "$migrations_dir" || return 1

	# STY-SQL-005: an enum constraint is a SQL `CHECK (... IN (...))` whose allowed values are string literals; each such literal must be uppercase. ast-grep has no SQL grammar, so the extraction is textual: join each migration to one line, split it into statements, and read the quoted values of every `IN (...)` list in a `CHECK` statement.
	while IFS= read -r file; do
		[ -n "$file" ] || continue
		while IFS= read -r statement; do
			[ -n "$statement" ] || continue
			case "$statement" in
			*CHECK*) ;;
			*) continue ;;
			esac
			while IFS= read -r list; do
				[ -n "$list" ] || continue
				while IFS= read -r value; do
					[ -n "$value" ] || continue
					found=$((found + 1))
					if [ "$value" != "$(printf '%s' "$value" | tr '[:lower:]' '[:upper:]')" ]; then
						printf 'error: %s: %s: enum constraint string %s is not uppercase\n' \
							"$id" "$file" "$value" >&2
						result=1
					fi
				done < <(printf '%s\n' "$list" | grep -oE "'[^']*'" | tr -d "'")
			done < <(printf '%s\n' "$statement" | grep -oE "IN \([^)]*\)")
		done < <(awk '{ printf "%s ", $0 } END { printf "\n" }' "$file" | tr ';' '\n')
	done < <(find "$migrations_dir" -maxdepth 1 -name '*.sql' | sort)

	# An empty parse means the extraction moved, not that the rule holds.
	if [ "$found" -eq 0 ]; then
		printf 'error: %s: extracted no enum constraint string from %s\n' \
			"$id" "$migrations_dir" >&2
		return 1
	fi

	return "$result"
}

check_sty_sql_006() {
	local id="STY-SQL-006"
	local migrations_dir="migrations"
	local config table result=0 count=0
	local -A allowed=()

	need_dir "$id" "$migrations_dir" || return 1

	config="$(rule_config "$id")" || return 2

	# Singular nouns that legitimately end in `s` (status, address, analysis, series, species, news ...) are named here; an empty list approves none, so every such name is reported until it is reviewed.
	while IFS= read -r table; do
		[ -n "$table" ] || continue
		allowed["$table"]=1
	done < <(jq -r '.singular_exceptions[]?' <<<"$config")

	# A table name is declared by `CREATE TABLE`; a plural final token is the violation.
	while IFS= read -r table; do
		[ -n "$table" ] || continue
		count=$((count + 1))
		if [ -n "${allowed[$table]+set}" ]; then
			continue
		fi
		if [[ $table == *s ]]; then
			printf 'error: %s: table name %s is plural; use a singular name\n' \
				"$id" "$table" >&2
			result=1
		fi
	done < <(grep -rhoiE 'CREATE TABLE( IF NOT EXISTS)?[[:space:]]+[A-Za-z_][A-Za-z0-9_]*' \
		"$migrations_dir"/*.sql 2>/dev/null | awk '{ print tolower($NF) }' | sort -u)

	if [ "$count" -eq 0 ]; then
		printf 'error: %s: extracted no CREATE TABLE name from %s\n' "$id" "$migrations_dir" >&2
		return 1
	fi

	return "$result"
}

check_sty_sql_008() {
	local id="STY-SQL-008"
	local migrations_dir="migrations"
	local file table cols col expected found=0 result=0
	local -a keys=()

	need_dir "$id" "$migrations_dir" || return 1

	# STY-SQL-008 constrains a table's own single-column primary key: the column must be named `<table_name>_id`.
	while IFS=$'\t' read -r file table cols; do
		[ -n "$table" ] || continue
		found=1
		IFS=',' read -r -a keys <<<"$cols"
		[ "${#keys[@]}" -eq 1 ] || continue
		col="${keys[0]}"
		expected="${table}_id"
		if [ "$col" != "$expected" ]; then
			printf 'error: %s: %s: table %s primary key column %s must be %s\n' \
				"$id" "$file" "$table" "$col" "$expected" >&2
			result=1
		fi
	done < <(for file in "$migrations_dir"/*.up.sql; do
		[ -f "$file" ] || continue
		awk -v file="$file" '
			{
				line = $0
				if (match(line, /CREATE[ \t]+TABLE[ \t]+(IF[ \t]+NOT[ \t]+EXISTS[ \t]+)?[A-Za-z_][A-Za-z0-9_]*/)) {
					name = substr(line, RSTART, RLENGTH)
					sub(/CREATE[ \t]+TABLE[ \t]+/, "", name)
					sub(/IF[ \t]+NOT[ \t]+EXISTS[ \t]+/, "", name)
					table = name
				}
				if (pk == 0 && match(line, /PRIMARY[ \t]+KEY[ \t]*\(/)) {
					rest = substr(line, RSTART + RLENGTH)
					pk = 1; depth = 1; acc = ""
				} else if (pk == 1) {
					rest = line
				} else next
				n = length(rest)
				for (i = 1; i <= n; i++) {
					c = substr(rest, i, 1)
					if (c == "(") { depth++; acc = acc c }
					else if (c == ")") { depth--; if (depth == 0) break; acc = acc c }
					else acc = acc c
				}
				if (depth == 0) {
					pk = 0
					gsub(/[ \t\r\n]+/, "", acc)
					printf "%s\t%s\t%s\n", file, table, acc
				}
			}
		' "$file"
	done)

	if [ "$found" -eq 0 ]; then
		printf 'error: %s: extracted no primary key under %s\n' "$id" "$migrations_dir" >&2
		return 1
	fi

	return "$result"
}

check_sty_sql_009() {
	local id="STY-SQL-009"
	local migrations_dir="migrations"
	local file stmt table pk locals ref_table expected locals_sorted expected_sorted
	local config current_table location
	local result=0 fk_count=0
	local -A pk_of=()
	local -A allowed=()

	need_dir "$id" "$migrations_dir" || return 1

	config="$(rule_config "$id")" || return 2

	# A foreign key named for its meaning rather than the referenced primary key is permitted only when `<table>::<column>` is recorded here; an empty list approves none, so every such name is reported until it is reviewed. This is for the second reference to one table, which cannot reuse the primary key name its other owners already carry.
	while IFS= read -r location; do
		[ -n "$location" ] || continue
		allowed["$location"]=1
	done < <(jq -r '.allowed_foreign_keys[]?' <<<"$config")

	# Each table's primary key, read from the table-level `PRIMARY KEY (...)` of its `CREATE TABLE`.
	while IFS= read -r file; do
		[ -n "$file" ] || continue
		while IFS= read -r stmt; do
			[ -n "$stmt" ] || continue
			if printf '%s' "$stmt" | grep -q 'CREATE TABLE'; then
				table="$(printf '%s' "$stmt" |
					sed -nE 's/.*CREATE TABLE[[:space:]]+([A-Za-z_][A-Za-z0-9_]*).*/\1/p')"
				pk="$(printf '%s' "$stmt" |
					grep -oE 'PRIMARY KEY[[:space:]]*\([^)]*\)' | head -n 1 |
					sed -E 's/.*\(([^)]*)\).*/\1/' | tr -d '[:space:]')"
				[ -n "$table" ] && [ -n "$pk" ] && pk_of["$table"]="$pk"
			fi
		done < <(tr '\n;' ' \n' <"$file")
	done < <(find "$migrations_dir" -maxdepth 1 -name '*.up.sql' | sort)

	if [ "${#pk_of[@]}" -eq 0 ]; then
		printf 'error: %s: no table primary key found in %s/*.up.sql\n' \
			"$id" "$migrations_dir" >&2
		return 1
	fi

	# A foreign key column must carry the exact primary key name of the table it references.
	while IFS= read -r file; do
		[ -n "$file" ] || continue
		current_table=""
		while IFS= read -r stmt; do
			[ -n "$stmt" ] || continue
			if printf '%s' "$stmt" | grep -q 'CREATE TABLE'; then
				current_table="$(printf '%s' "$stmt" |
					sed -nE 's/.*CREATE TABLE[[:space:]]+([A-Za-z_][A-Za-z0-9_]*).*/\1/p')"
			fi
			while IFS= read -r clause; do
				[ -n "$clause" ] || continue
				fk_count=$((fk_count + 1))
				locals="$(printf '%s' "$clause" |
					sed -E 's/^.*FOREIGN KEY[[:space:]]*\(([^)]*)\).*$/\1/' | tr -d '[:space:]')"
				ref_table="$(printf '%s' "$clause" |
					sed -E 's/^.*REFERENCES[[:space:]]+([A-Za-z_][A-Za-z0-9_]*).*$/\1/')"
				expected="${pk_of[$ref_table]:-}"
				if [ -z "$expected" ]; then
					printf 'error: %s: %s: foreign key references %s, whose primary key is not declared in %s\n' \
						"$id" "$file" "$ref_table" "$migrations_dir" >&2
					result=1
					continue
				fi
				# A composite foreign key names the primary key's columns; the order of the two lists is correspondence, not naming, so the names are compared as a set.
				locals_sorted="$(printf '%s' "$locals" | tr ',' '\n' | sort | paste -sd, -)"
				expected_sorted="$(printf '%s' "$expected" | tr ',' '\n' | sort | paste -sd, -)"
				if [ "$locals_sorted" != "$expected_sorted" ]; then
					# The exemption names the exact reference that was reviewed -- its owner, column, referenced table and referenced primary key -- so re-pointing the same column at another table is reported again.
					location="${current_table}::${locals_sorted}->${ref_table}(${expected_sorted})"
					if [ -n "${allowed[$location]+set}" ]; then
						continue
					fi
					printf 'error: %s: %s: foreign key column %s must use the primary key name %s of %s; record "%s" in allowed_foreign_keys to name it for its meaning\n' \
						"$id" "$file" "$locals" "$expected" "$ref_table" "$location" >&2
					result=1
				fi
			done < <(printf '%s' "$stmt" |
				grep -oE 'FOREIGN KEY[[:space:]]*\([^)]*\)[[:space:]]*REFERENCES[[:space:]]+[A-Za-z_][A-Za-z0-9_]*')
		done < <(tr '\n;' ' \n' <"$file")
	done < <(find "$migrations_dir" -maxdepth 1 -name '*.up.sql' | sort)

	if [ "$fk_count" -eq 0 ]; then
		printf 'error: %s: no FOREIGN KEY clause found in %s/*.up.sql\n' \
			"$id" "$migrations_dir" >&2
		return 1
	fi

	return "$result"
}

check_sty_sql_010() {
	local id="STY-SQL-010"
	local migrations_dir="migrations"
	local matches file line name type result=0

	need_dir "$id" "$migrations_dir" || return 1

	# The declared column type is the only mechanical signal for the rule's data-type categories: a BOOLEAN column must carry an is_/has_/can_ prefix and a DATE column an _at/_date suffix.
	matches="$(grep -rEnE \
		'^[[:space:]]+[a-z][a-z0-9_]*[[:space:]]+(BOOLEAN|DATE)\b|^[[:space:]]*ADD[[:space:]]+COLUMN[[:space:]]+[a-z][a-z0-9_]*[[:space:]]+(BOOLEAN|DATE)\b' \
		--include='*.up.sql' "$migrations_dir" |
		sed -E 's/^([^:]+):([0-9]+):[[:space:]]*(ADD COLUMN[[:space:]]+)?([a-z][a-z0-9_]*)[[:space:]]+(BOOLEAN|DATE)\b.*/\1\t\2\t\4\t\5/')"

	while IFS=$'\t' read -r file line name type; do
		[ -n "$name" ] || continue
		case "$type" in
		BOOLEAN)
			if [[ ! $name =~ ^(is|has|can)_ ]]; then
				printf 'error: %s: %s:%s: boolean column %s must start with is_/has_/can_\n' \
					"$id" "$file" "$line" "$name" >&2
				result=1
			fi
			;;
		DATE)
			if [[ ! $name =~ _(at|date)$ ]]; then
				printf 'error: %s: %s:%s: date column %s must end with _at or _date\n' \
					"$id" "$file" "$line" "$name" >&2
				result=1
			fi
			;;
		esac
	done <<<"$matches"

	return "$result"
}

check_sty_sql_011() {
	local id="STY-SQL-011"
	local migrations_dir="migrations"
	local sqlx_dir="src/lib/infrastructure/outbound/sqlx"
	local trigger_re='(CREATE|DROP)[[:space:]]+(TEMP[[:space:]]+|TEMPORARY[[:space:]]+)?TRIGGER[[:space:]]+(IF[[:space:]]+(NOT[[:space:]]+)?EXISTS[[:space:]]+)?["`[]?[A-Za-z_][A-Za-z0-9_]*'
	local file line text name count=0 result=0

	need_dir "$id" "$migrations_dir" || return 1
	need_dir "$id" "$sqlx_dir" || return 1

	# Triggers are declared in the migration SQL and in the SQL string literals of the sqlx outbound adapter tree. ast-grep cannot parse SQL, so each declaration is read textually: line comments are dropped so prose about a trigger is not read as one, then the name after the TRIGGER keyword is compared to the required `tg_` prefix.
	while IFS= read -r file; do
		[ -n "$file" ] || continue
		while IFS=: read -r line text; do
			[ -n "$text" ] || continue
			name="${text##* }"
			name="${name#[\"\`\[]}"
			count=$((count + 1))
			case "$name" in
			tg_*) ;;
			*)
				printf 'error: %s: %s:%s: trigger %s must be named with the tg_ prefix\n' \
					"$id" "$file" "$line" "$name" >&2
				result=1
				;;
			esac
		done < <(sed -E 's@(--|//).*$@@' "$file" | grep -noiE "$trigger_re")
	done < <(find "$migrations_dir" "$sqlx_dir" -type f \( -name '*.sql' -o -name '*.rs' \) | sort)

	if [ "$count" -eq 0 ]; then
		printf 'error: %s: no trigger statement found in %s or %s\n' \
			"$id" "$migrations_dir" "$sqlx_dir" >&2
		return 1
	fi

	return "$result"
}

check_sty_sql_012() {
	local id="STY-SQL-012"
	local migrations_dir="migrations"
	local decl file name result=0
	local -a files=()

	need_dir "$id" "$migrations_dir" || return 1

	mapfile -t files < <(find "$migrations_dir" -maxdepth 1 -name '*.sql' | sort)
	if [ "${#files[@]}" -eq 0 ]; then
		printf 'error: %s: no migration under %s\n' "$id" "$migrations_dir" >&2
		return 1
	fi

	# A function is declared by `CREATE [OR REPLACE] [TEMP|TEMPORARY] FUNCTION [IF NOT EXISTS] <name>` and dropped by `DROP FUNCTION [IF EXISTS] <name>`; the name that follows the `FUNCTION` keyword must carry the `fn_` prefix.
	decl='(CREATE[[:space:]]+(OR[[:space:]]+REPLACE[[:space:]]+)?(TEMP(ORARY)?[[:space:]]+)?|DROP[[:space:]]+)FUNCTION[[:space:]]+(IF[[:space:]]+(NOT[[:space:]]+)?EXISTS[[:space:]]+)?"?[A-Za-z_][A-Za-z0-9_]*"?'

	for file in "${files[@]}"; do
		while IFS= read -r name; do
			[ -n "$name" ] || continue
			name="${name%\"}"
			name="${name#\"}"
			if [[ $name != fn_* ]]; then
				printf 'error: %s: %s: function %s must carry the fn_ prefix\n' \
					"$id" "$file" "$name" >&2
				result=1
			fi
		done < <(tr -s '[:space:]' ' ' <"$file" |
			grep -ioE "$decl" |
			sed -E 's/.*[[:space:]]//')
	done

	return "$result"
}

check_pers_022() {
	local id="PERS-022"
	local target="src/lib/infrastructure/outbound/sqlx/unit_of_work.rs"

	need_file "$id" "$target" || return 1

	# The write-intent opener must issue `BEGIN IMMEDIATE`. A deferred
	# transaction pins its snapshot at the first read and fails on the upgrade
	# with SQLITE_BUSY_SNAPSHOT instead of waiting for the lock.
	if ! awk '/fn begin_write/,/^    }/' "$target" | grep -q 'begin_with('; then
		printf 'error: %s: %s: begin_write must open the transaction with a custom statement\n' \
			"$id" "$target" >&2
		return 1
	fi

	if ! grep -q 'BEGIN IMMEDIATE' "$target"; then
		printf 'error: %s: %s: the write-intent statement must be BEGIN IMMEDIATE\n' \
			"$id" "$target" >&2
		return 1
	fi

	return 0
}

check_test_001() { scan_short TEST-001 src; }

check_test_002() {
	local id="TEST-002"
	local port_dir="src/lib/domain/port"
	local app_port_dir="src/lib/application/port"
	local config matches file trait result=0
	local -A exempt=()

	need_dir "$id" "$port_dir" || return 1
	need_dir "$id" "$app_port_dir" || return 1

	config="$(rule_config "$id")" || return 2

	# The unit-of-work ports cannot be `mockall`-generated: their accessors return borrowed opaque views, `commit`/`rollback` consume `self`, and the factory carries an associated type.
	while IFS= read -r trait; do
		[ -n "$trait" ] || continue
		exempt["$trait"]=1
	done < <(jq -r '.exempt_traits[]?' <<<"$config")

	# test-002 extracts every external-dependency trait (port) declared without `mockall`'s automock attribute; the exemption comparison happens here because an ast-grep rule cannot read rule_enforcer.yaml.
	matches="$(scan_json "$id" "$port_dir" "$app_port_dir")" || return 1
	[ -n "$matches" ] || return 0

	while IFS=$'\t' read -r file trait; do
		[ -n "$trait" ] || continue
		if [ -n "${exempt[$trait]+set}" ]; then
			continue
		fi
		printf 'error: %s: %s: external dependency %s is declared without a mockall automock attribute; add #[cfg_attr(test, mockall::automock)]\n' \
			"$id" "$file" "$trait" >&2
		result=1
	done < <(printf '%s\n' "$matches" |
		jq -r '[.file, .metaVariables.single.TRAIT.text] | @tsv')

	return "$result"
}

check_test_004() {
	local id="TEST-004"
	local handler_dir="src/lib/infrastructure/inbound/rest/handler"
	local file dto test_line line text found=0 result=0
	local -a dtos=()

	need_dir "$id" "$handler_dir" || return 1

	# Every payload DTO declaration under the handler tree.
	while IFS= read -r file; do
		[ -n "$file" ] || continue

		# The payload DTOs the file declares: top-level structs named with the rule's `<Context>Request` / `<Context>Query` / `<Context>Response` suffix.
		mapfile -t dtos < <(sed -nE \
			's/^[[:space:]]*(pub(\([^)]*\))? )?struct ([A-Za-z0-9_]+(Request|Query|Response))[[:space:]]*[({].*/\3/p' "$file")
		[ "${#dtos[@]}" -gt 0 ] || continue
		found=$((found + 1))

		# The unit-test module lives in the file under test (TEST-001), so the DTO's own file is where an isolated test of it would appear.
		test_line="$(grep -nE '^#\[cfg\(test\)\]' "$file" | head -n 1 | cut -d: -f1)"
		[ -n "$test_line" ] || continue

		# A test that names the payload DTO exercises it directly.
		for dto in "${dtos[@]}"; do
			while IFS=: read -r line text; do
				[ -n "$text" ] || continue
				printf 'error: %s: %s:%s: the test module names the payload DTO %s; test the handler that consumes it (found: %s)\n' \
					"$id" "$file" "$((test_line + line - 1))" "$dto" \
					"$(printf '%s' "$text" | sed 's/^[[:space:]]*//')" >&2
				result=1
			done < <(tail -n +"$test_line" "$file" |
				sed -E 's@//.*$@@' |
				grep -nE "(^|[^A-Za-z0-9_])${dto}([^A-Za-z0-9_]|$)")
		done
	done < <(find "$handler_dir" -name '*.rs' | sort)

	if [ "$found" -eq 0 ]; then
		printf 'error: %s: extracted no payload DTO from %s\n' "$id" "$handler_dir" >&2
		return 1
	fi

	return "$result"
}

check_test_007() {
	# test-007 extracts every function that both uses SECRET_PASSWORD and asserts a password outcome — a test whose subject is password behavior (policy validation, wrong-password rejection, change-password, hashing, verification).
	scan_short TEST-007 src
}

# check_test_017 — an application test is `async` (TEST-017).
check_test_017() { need_dir "TEST-017" "src/lib/application" && scan_short TEST-017 "src/lib/application"; }

check_test_019() {
	need_dir "TEST-019" "src/lib/domain/model" || return 1

	# test-019 matches a test construct — a `#[cfg(test)]`/`#[cfg_attr(test, ...)]` attribute, a `#[test]` (or `#[<path>::test]`), a `mod test`/`mod tests`, or a `mockall`/`automock` name.
	scan_short TEST-019 "src/lib/domain/model"
}

# check_test_052 — an outbound adapter that drives a native binary is covered by an integration test in the same file (TEST-052).
check_test_052() {
	local id="TEST-052"
	local outbound="src/lib/infrastructure/outbound"
	local file test_line test_text seam error_type variant
	local found=0 result=0
	local -A production_variants=()

	need_dir "$id" "$outbound" || return 1

	# A native-binary adapter spawns a child process.
	while IFS= read -r file; do
		[ -n "$file" ] || continue
		found=$((found + 1))

		# Clause 1 — an integration test module in the same file.
		test_line="$(grep -nE '^[[:space:]]*(pub[[:space:]]+)?mod tests?\b' "$file" |
			head -n 1 | cut -d: -f1)"
		if [ -z "$test_line" ] ||
			[ "$(sed -n "1,${test_line}p" "$file" | grep -cE '#\[cfg\(test\)\]')" -eq 0 ]; then
			printf 'error: %s: %s: a native-binary adapter must carry a #[cfg(test)] integration test module in the same file\n' \
				"$id" "$file" >&2
			result=1
			continue
		fi
		test_text="$(tail -n +"$test_line" "$file")"

		# Clause 2 — the test-only program seam: a constructor that binds an explicit `program`, driven by the tests instead of the real binary.
		seam="$(grep -oE 'fn [A-Za-z_][A-Za-z0-9_]*\([^)]*\bprogram\b' "$file" |
			head -n 1 | sed -E 's/^fn ([A-Za-z_][A-Za-z0-9_]*).*/\1/')"
		if [ -z "$seam" ]; then
			printf 'error: %s: %s: the adapter declares no test-only program seam (a constructor taking the program)\n' \
				"$id" "$file" >&2
			result=1
		elif ! grep -qE "\b${seam}\(" <<<"$test_text"; then
			printf 'error: %s: %s: the test module never drives the program seam %s\n' \
				"$id" "$file" "$seam" >&2
			result=1
		fi

		# Clause 3 — a stub executable: the tests write an executable script.
		# The probes read `test_text` through a here-string, not a pipe: `grep -q`
		# exits on its first match, and a piped writer would then die of SIGPIPE
		# under `set -o pipefail`, turning a match into a failure.
		if ! grep -qE 'set_mode\(0o' <<<"$test_text" ||
			! grep -qF '#!/bin/sh' <<<"$test_text"; then
			printf 'error: %s: %s: the test module does not write an executable stub (needs a #!/bin/sh script and set_mode)\n' \
				"$id" "$file" >&2
			result=1
		fi

		# Clause 4 — every child outcome is asserted.
		error_type="$(tr '\n' ' ' <"$file" |
			grep -oE 'crate::domain::port::(\{[^}]*\}|error::[A-Za-z0-9_]+)' |
			grep -oE '[A-Za-z0-9_]+Error' | head -n 1)"
		if [ -z "$error_type" ]; then
			printf 'error: %s: %s: the adapter imports no domain port error type\n' \
				"$id" "$file" >&2
			result=1
			continue
		fi

		production_variants=()
		while IFS= read -r variant; do
			[ -n "$variant" ] || continue
			production_variants["$variant"]=1
		done < <(sed -n "1,$((test_line - 1))p" "$file" |
			grep -oE "${error_type}::[A-Za-z0-9_]+" |
			sed "s/^${error_type}:://" | sort -u)

		for variant in "${!production_variants[@]}"; do
			if ! grep -qF "${error_type}::${variant}" <<<"$test_text"; then
				printf 'error: %s: %s: child outcome %s::%s is returned but not asserted by the test module\n' \
					"$id" "$file" "$error_type" "$variant" >&2
				result=1
			fi
		done
		if ! grep -qE '\.ok_or\(|Ok\(Some\(' <<<"$test_text"; then
			printf 'error: %s: %s: the test module asserts no successful child outcome\n' \
				"$id" "$file" >&2
			result=1
		fi
	done < <(grep -rlE 'Command::new\(' "$outbound" --include='*.rs' | sort)

	if [ "$found" -eq 0 ]; then
		printf 'error: %s: no native-binary adapter found under %s\n' "$id" "$outbound" >&2
		return 1
	fi

	return "$result"
}

# check_test_058 — the own-instance marker, the container a case starts, and its reason (TEST-058).
check_test_058() {
	local id="TEST-058"

	# The audit reads the AST, never the text: a container call can hide behind any
	# name, and a reason is a marker keyword rather than a word in the source. An
	# own-instance test is always allowed to start its container; the escape from
	# clause (a) is the marker itself.
	python3 - "$id" <<'PY'
import ast
import pathlib
import sys

rule = sys.argv[1]
root = pathlib.Path("test/system")
reasons = {"first_boot", "restart", "global_filesystem", "log_sink", "exact_collection", "process_state"}
lifecycle = {"start", "stop", "restart", "start_expecting_failure", "start_instance"}
fixtures = {"server", "sut", "root_token", "image", "_shared_server"}
problems = []


def call_reason(node):
    """The line and reason of an `own_instance` decorator, or `(None, None)`."""
    for decorator in node.decorator_list:
        if isinstance(decorator, ast.Call) and getattr(decorator.func, "attr", None) == "own_instance":
            reason = next(
                (
                    keyword.value.value
                    for keyword in decorator.keywords
                    if keyword.arg == "reason" and isinstance(keyword.value, ast.Constant)
                ),
                None,
            )
            return decorator.lineno, reason
    return None, None


def module_marker(tree):
    """The line and reason of a module-level `pytestmark`, or `(None, None)`."""
    for node in tree.body:
        if not isinstance(node, ast.Assign):
            continue
        if not any(getattr(target, "id", None) == "pytestmark" for target in node.targets):
            continue
        value = node.value
        if isinstance(value, ast.Call) and getattr(value.func, "attr", None) == "own_instance":
            reason = next(
                (
                    keyword.value.value
                    for keyword in value.keywords
                    if keyword.arg == "reason" and isinstance(keyword.value, ast.Constant)
                ),
                None,
            )
            return node.lineno, reason
    return None, None


def called(node):
    """Every function name the node calls, by attribute or bare name."""
    names = set()
    for child in ast.walk(node):
        if isinstance(child, ast.Call):
            func = child.func
            names.add(func.attr if isinstance(func, ast.Attribute) else getattr(func, "id", ""))
    return names


for path in sorted(root.glob("*.py")):
    if path.name == "conftest.py":
        continue
    text = path.read_text(encoding="utf-8")
    tree = ast.parse(text, filename=str(path))
    module_line, module_reason = module_marker(tree)

    for number, line in enumerate(text.splitlines(), 1):
        for needle in ("docker run", "docker stop", "docker rm"):
            if needle in line:
                problems.append(f"{path}:{number}: drives {needle!r} directly; the harness owns container lifecycle")

    for node in ast.walk(tree):
        if isinstance(node, ast.ImportFrom) and node.module == "conftest":
            for alias in node.names:
                if alias.name in fixtures:
                    problems.append(f"{path}:{node.lineno}: imports the {alias.name!r} fixture; request it instead")

    if module_line is not None and module_reason not in reasons:
        problems.append(f"{path}:{module_line}: module reason {module_reason!r} is outside the closed set")

    for node in tree.body:
        if not isinstance(node, ast.FunctionDef) or not node.name.startswith("test_"):
            continue
        line, reason = call_reason(node)
        parameters = {argument.arg for argument in node.args.args}
        own = "sut" in parameters or bool(called(node) & lifecycle)
        if own and module_line is None and line is None:
            problems.append(f"{path}:{node.lineno}: starts its own container without own_instance(reason=...)")
        if not own and line is not None:
            problems.append(f"{path}:{line}: marked own_instance but starts no own container")
        if line is not None and reason not in reasons:
            problems.append(f"{path}:{line}: reason {reason!r} is outside the closed set")

for problem in problems:
    print(f"error: {rule}: {problem}", file=sys.stderr)
sys.exit(1 if problems else 0)
PY
}

# check_test_060 — a logging test uses #[traced_test] and installs no subscriber of its own (TEST-060).
check_test_060() {
	local id="TEST-060"
	local src_dir="src"
	local file forbidden violation result=0

	need_dir "$id" "$src_dir" || return 1

	# Clause 1 — no logging test installs its own subscriber or capture writer.
	while IFS= read -r forbidden; do
		[ -n "$forbidden" ] || continue
		printf 'error: %s: %s: a logging test uses #[traced_test] instead of a subscriber of its own\n' \
			"$id" "$forbidden" >&2
		result=1
	done < <(grep -rnE 'fn (capture_logs|captured_logs)\(|struct CaptureWriter\b|MakeWriter|subscriber::set_default\(' \
		"$src_dir" --include='*.rs' || true)

	# Clause 2 — every logs_contain/logs_assert call sits in a #[traced_test] function.
	while IFS= read -r file; do
		[ -n "$file" ] || continue
		while IFS= read -r violation; do
			[ -n "$violation" ] || continue
			printf 'error: %s: %s: a function asserting on logs is not annotated #[traced_test]\n' \
				"$id" "$violation" >&2
			result=1
		done < <(awk '
			FNR == 1 { attrs = ""; in_fn = 0 }
			/^[[:space:]]*#!?\[/ || /^[[:space:]]*\/\// { attrs = attrs "\n" $0; next }
			/^[[:space:]]*$/ { attrs = ""; next }
			/^[[:space:]]*(pub([[:space:]]*\([^)]*\))?[[:space:]]+)?(async[[:space:]]+)?fn[[:space:]]+[A-Za-z_]/ {
				in_fn = 1
				fn_line = FNR
				fn_annotated = (attrs ~ /traced_test/)
				attrs = ""
				next
			}
			in_fn {
				if ($0 ~ /logs_(contain|assert)[[:space:]]*\(/ && !fn_annotated) {
					printf "%s:%d\n", FILENAME, fn_line
					in_fn = 0
					next
				}
				if ($0 ~ /^    }$/) {
					in_fn = 0
				}
			}
			{ attrs = "" }
		' "$file")
	done < <(grep -rlE 'logs_(contain|assert)[[:space:]]*\(' "$src_dir" --include='*.rs' | sort)

	return "$result"
}

# check_test_061 — no Allure usage remains: no import, decorator, attribute, dependency or results toggle (TEST-061).
check_test_061() {
	local id="TEST-061"
	local status=0 output
	local -a paths=(src test script Cargo.toml Cargo.lock requirements.txt devenv.nix .github docs AGENTS.md .opencode)

	# Textual inventory over the source, tooling and documentation trees. The archived OpenSpec changes are history and
	# are not scanned; this check's registry line and the rulebook row that defines it are the only text that names the
	# word by construction.
	output="$(grep -rIniE 'allure' "${paths[@]}" \
		--exclude=rule_enforcer.sh \
		--exclude=TechnicalDesign.md \
		--exclude-dir=__pycache__ \
		--exclude-dir=node_modules \
		--exclude-dir=generated 2>&1)" || status=$?
	if [ "$status" -eq 0 ]; then
		printf '%s\n' "$output"
		return 1
	fi
	if [ "$status" -gt 1 ]; then
		printf 'error: %s: %s\n' "$id" "$output" >&2
		return 2
	fi
	return 0
}

# check_test_062 — every system case declares its scenarios with @scenario and a well-formed identifier (TEST-062).
check_test_062() {
	local id="TEST-062"

	need_dir "$id" "test/system" || return 1

	# The audit reads the AST so a stacked decorator, an alias or a call in a docstring cannot satisfy it.
	python3 - "$id" <<'PY'
import ast
import pathlib
import re
import sys

rule = sys.argv[1]
identifier = re.compile(r"^SCN-[A-Z0-9-]+-\d{3}-[A-Z]$")
types = {"POSITIVE", "NEGATIVE", "BOUNDARY", "SECURITY", "ERROR_HANDLING", "RECOVERY", "ALTERNATE_FLOW", "BUSINESS_RULE"}
case_types = {"positive", "negative", "boundary", "security", "error_handling", "recovery", "alternate_flow", "business_rule"}
problems = []


def is_scenario(node):
    if not isinstance(node, ast.Call):
        return False
    function = node.func
    return (isinstance(function, ast.Name) and function.id == "scenario") or (
        isinstance(function, ast.Attribute) and function.attr == "scenario"
    )


def case_type(node):
    if isinstance(node, ast.Name) and node.id in case_types:
        return node.id
    if isinstance(node, ast.Attribute) and node.attr in case_types:
        return node.attr
    return None


for path in sorted(pathlib.Path("test/system").glob("*.py")):
    tree = ast.parse(path.read_text(encoding="utf-8"), filename=str(path))
    for node in tree.body:
        if not isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)) or not node.name.startswith("test_"):
            continue
        declared = 0
        kinds = [kind for decorator in node.decorator_list if (kind := case_type(decorator)) is not None]
        if len(set(kinds)) > 1:
            problems.append(f"{path}:{node.lineno}: {node.name} declares more than one case-level type")
        for decorator in node.decorator_list:
            if not is_scenario(decorator):
                continue
            declared += 1
            arguments = decorator.args
            if not arguments or not isinstance(arguments[0], ast.Constant) or not isinstance(arguments[0].value, str):
                problems.append(f"{path}:{decorator.lineno}: {node.name} carries no string scenario identifier")
                continue
            if not identifier.fullmatch(arguments[0].value):
                problems.append(f"{path}:{decorator.lineno}: {node.name} cites {arguments[0].value!r}, not SCN-<capability>-<number>-<letter>")
            if decorator.keywords:
                problems.append(f"{path}:{decorator.lineno}: {node.name} passes a keyword argument to @scenario")
            if len(arguments) > 2:
                problems.append(f"{path}:{decorator.lineno}: {node.name} passes more than an identifier and a type")
            elif len(arguments) == 2:
                kind = arguments[1]
                if not isinstance(kind, ast.Attribute) or kind.attr not in types:
                    problems.append(f"{path}:{decorator.lineno}: {node.name} declares a type outside the closed set")
        if declared == 0:
            detail = " declares a case-level type but no scenario" if kinds else " declares no scenario"
            problems.append(f"{path}:{node.lineno}: {node.name}{detail}")

for problem in problems:
    print(f"error: {rule}: {problem}", file=sys.stderr)
sys.exit(1 if problems else 0)
PY
}

# check_test_063 — a system feature-area module imports shared code only from conftest.py, the harness, the generated client, the standard library or a third-party package — never from another test/system/*.py feature-area module; a helper two feature modules need moves into conftest.py or the harness (TEST-063).
check_test_063() {
	local id="TEST-063"
	local surface="test/system"
	local matches file line module names candidate result=0
	local -a allowed=() candidates=()
	local -A sibling=() permitted=()

	need_dir "$id" "$surface" || return 1

	# The shared code a system module may import from a sibling is data: a new shared module is added to rule_enforcer.yaml, never by editing this function.
	config_list "$id" allowed_modules allowed || return 2

	# An allowlist entry that rots is an error: every configured module must exist on the surface.
	for candidate in "${allowed[@]}"; do
		permitted["$candidate"]=1
		if [ ! -f "$surface/$candidate.py" ]; then
			printf 'error: %s: configured shared module %s does not exist\n' \
				"$id" "$surface/$candidate.py" >&2
			result=1
		fi
	done
	[ "$result" -eq 0 ] || return 1

	# The banned set is the surface's own module stems, conftest.py included (permitted above).
	for file in "$surface"/*.py; do
		[ -f "$file" ] || continue
		candidate="${file##*/}"
		sibling["${candidate%.py}"]=1
	done

	# test-063 extracts the module path of every import statement on the surface, plus the names a from-import brings in.
	matches="$(scan_json "$id" --globs "$surface/*.py" "$surface")" || return 1
	require_matches "$id" "import from $surface" "$matches" || return 1

	while IFS=$'\t' read -r file line module names; do
		[ -n "$module" ] || continue
		candidates=()
		# A relative import carries its dots inside the module path; strip them so `from .gallery import x` still compares as `gallery`.
		module="${module#"${module%%[!.]*}"}"
		if [ -n "$module" ]; then
			candidates+=("${module%%.*}")
		else
			# A prefix-only relative import names its sibling modules in the import list: `from . import gallery` is a `gallery` import.
			mapfile -t candidates < <(printf '%s\n' "$names" | tr ' ' '\n')
		fi
		for candidate in "${candidates[@]}"; do
			candidate="${candidate%%.*}"
			[ -n "$candidate" ] || continue
			if [ -n "${sibling[$candidate]+set}" ] && [ -z "${permitted[$candidate]+set}" ]; then
				printf 'error: %s: %s:%s: imports %s, a sibling feature-area module; move the shared helper into conftest.py or the harness\n' \
					"$id" "$file" "$line" "$candidate" >&2
				result=1
			fi
		done
	done < <(printf '%s\n' "$matches" |
		jq -r '[.file, ((.range.start.line + 1) | tostring),
			(.metaVariables.single.MODULE.text // ""),
			((.metaVariables.multi.NAMES // [])
				| map(.text)
				| map(select(test("^[A-Za-z_][A-Za-z0-9_]*$")))
				| join(" "))] | @tsv' |
		sort -t$'\t' -k1,1 -k2,2n |
		uniq)

	return "$result"
}

# check_obs_001 — the domain must not log: emit log events only from the application and infrastructure layers (OBS-001).
check_obs_001() { need_dir "OBS-001" "src/lib/domain" && scan_short OBS-001 "src/lib/domain"; }

check_obs_003() {
	local id="OBS-003"
	local matches file line text masked name hit result=0
	local -a names=()

	# The values OBS-003 forbids are named here as data: a new error variable name or raw client field is added to rule_enforcer.yaml, never by editing this function.
	config_list "$id" denied_values names || return 2

	# obs-003 extracts every non-test tracing log macro invocation.
	matches="$(scan_json "$id" src)" || return 1
	require_matches "$id" "tracing log macro invocation from src" "$matches" || return 1

	while IFS=$'\t' read -r file line text; do
		[ -n "$text" ] || continue
		# Message strings are masked so a prose word (`error`, `body`) inside one is not read as a formatted value; interpolation (`{name}`) is the one form that lives inside the string, so it is tested on the raw text.
		masked="$(sed -E 's/"[^"]*"/""/g' <<<"$text")"
		for name in "${names[@]}"; do
			hit=""
			if [[ $masked =~ [%?][[:space:]]*${name}[[:space:]]*([^.A-Za-z0-9_]|$) ]]; then
				hit="the Display/Debug sigil on a value"
			fi
			if [[ $text =~ \{[[:space:]]*${name}[[:space:]]*[:}] ]]; then
				hit="an interpolated value"
			fi
			if [[ $masked =~ [,(][[:space:]]*${name}[[:space:]]*[,)] ]]; then
				hit="a Display argument"
			fi
			if [ -n "$hit" ]; then
				printf 'error: %s: %s:%s: logs %s named %s; log a stable classification instead (found: %s)\n' \
					"$id" "$file" "$line" "$hit" "$name" "$text" >&2
				result=1
			fi
		done
	done < <(printf '%s\n' "$matches" |
		jq -r '[.file, ((.range.start.line + 1) | tostring),
			(.text | gsub("\\s+"; " "))] | @tsv')

	return "$result"
}

# check_obs_004 — a type that holds a secret or personal data must not derive a `Debug` that exposes it (OBS-004). § 4 names the secret-bearing and the personal-data-bearing types; obs-004 extracts each struct declaration, each struct that derives `Debug`, and each manual `Debug` impl under src/lib/domain/model/.
check_obs_004() {
	local id="OBS-004"
	local model_dir="src/lib/domain/model"
	local config matches file type name body result=0
	local -a secret_names=()
	local -a personal_names=()
	local -a protected_names=()
	local -A secret_types=()
	local -A personal_types=()
	local -A declared=()

	config="$(rule_config "$id")" || return 2

	while IFS= read -r type; do
		[ -n "$type" ] || continue
		secret_types["$type"]=1
	done < <(jq -r '.secret_types[]?' <<<"$config")
	while IFS= read -r type; do
		[ -n "$type" ] || continue
		personal_types["$type"]=1
	done < <(jq -r '.personal_data_types[]?' <<<"$config")
	while IFS= read -r name; do
		[ -n "$name" ] || continue
		secret_names+=("$name")
	done < <(jq -r '.secret_fields[]?' <<<"$config")
	while IFS= read -r name; do
		[ -n "$name" ] || continue
		personal_names+=("$name")
	done < <(jq -r '.personal_data_fields[]?' <<<"$config")

	if [ "${#secret_types[@]}" -eq 0 ] || [ "${#secret_names[@]}" -eq 0 ] ||
		[ "${#personal_types[@]}" -eq 0 ] || [ "${#personal_names[@]}" -eq 0 ]; then
		printf 'error: %s: rule_enforcer.yaml declares no secret_types, secret_fields, personal_data_types or personal_data_fields\n' "$id" >&2
		return 2
	fi

	# A derived or manual `Debug` must print neither a secret nor a personal-data field.
	protected_names=("${secret_names[@]}" "${personal_names[@]}")

	need_dir "$id" "$model_dir" || return 1

	matches="$(scan_json "$id" src)" || return 1
	require_matches "$id" "struct or Debug impl from $model_dir" "$matches" || return 1

	# Presence: every type § 4 names is declared under the model directory.
	while IFS= read -r type; do
		[ -n "$type" ] || continue
		declared["$type"]=1
	done < <(printf '%s\n' "$matches" |
		jq -r '.metaVariables.single.DECL.text // empty,
			.metaVariables.single.DERIVED.text // empty,
			.metaVariables.single.IMPL.text // empty')
	for type in "${!secret_types[@]}"; do
		if [ -z "${declared[$type]+set}" ]; then
			printf 'error: %s: secret-bearing type %s is not declared in %s\n' \
				"$id" "$type" "$model_dir" >&2
			result=1
		fi
	done
	for type in "${!personal_types[@]}"; do
		if [ -z "${declared[$type]+set}" ]; then
			printf 'error: %s: personal-data-bearing type %s is not declared in %s\n' \
				"$id" "$type" "$model_dir" >&2
			result=1
		fi
	done

	# A `Debug` derive prints every field; a field named after a secret or a piece of personal data exposes it.
	while IFS=$'\t' read -r file type name; do
		[ -n "$name" ] || continue
		if printf '%s\n' "${protected_names[@]}" | grep -qxF "$name"; then
			printf 'error: %s: %s: %s derives Debug, exposing protected field %s\n' \
				"$id" "$file" "$type" "$name" >&2
			result=1
		fi
	done < <(printf '%s\n' "$matches" |
		jq -r 'select(.metaVariables.single.DERIVED) |
			.file as $file | .metaVariables.single.DERIVED.text as $type |
			.metaVariables.multi.DERIVED_FIELDS[]?.text |
			select(test(":")) |
			[$file, $type,
				(capture("(?<name>[A-Za-z_][A-Za-z0-9_]*)[[:space:]]*:").name)] | @tsv')

	# A manual `Debug` impl must not print a secret or personal-data field.
	while IFS=$'\t' read -r file type body; do
		[ -n "$type" ] || continue
		for name in "${protected_names[@]}"; do
			if printf '%s' "$body" | grep -Eq "self\\.${name}\\b"; then
				printf 'error: %s: %s: impl Debug for %s prints protected field %s\n' \
					"$id" "$file" "$type" "$name" >&2
				result=1
			fi
		done
	done < <(printf '%s\n' "$matches" |
		jq -r 'select(.metaVariables.single.IMPL) |
			[.file, .metaVariables.single.IMPL.text, (.text | gsub("\\s+"; " "))] | @tsv')

	return "$result"
}

check_obs_006() {
	local id="OBS-006"
	local matches file line b64 text level event expected exp_level exp_fields
	local entry body fields sites=0
	local -a field_names=() expected_field_names=()
	local -A catalog=()
	local -A seen=()
	local -a findings=()

	# OBS-006's catalog is the specification's table (`REQ-LOGGING-010`), whose
	# columns are event, severity, fields and recorded when.
	if [ ! -f "$SECURITY_CATALOG" ]; then
		printf 'error: %s: missing %s\n' "$id" "$SECURITY_CATALOG" >&2
		return 1
	fi
	while IFS=$'\t' read -r event level fields; do
		[ -n "$event" ] || continue
		catalog["$event"]="$level|$fields"
		seen["$event"]=0
	done < <(awk '
		function trim(s) { gsub(/^[[:space:]]+|[[:space:]]+$/, "", s); return s }

		/^The security-event catalog:$/ { in_cat = 1; next }
		in_cat && /^### Requirement:/ { in_cat = 0 }
		in_cat && /^---/ { in_cat = 0 }
		in_cat && /^\|/ {
			n = split($0, c, "|")
			if (n < 6) next
			event = trim(c[2]); level = trim(c[3]); fields = trim(c[4])
			gsub(/`/, "", event); gsub(/`/, "", level); gsub(/`/, "", fields)
			if (event == "Event" || event ~ /^-+$/) next
			if (event !~ /^[a-z][a-z0-9_]*$/) next
			nf = split(fields, f, ",")
			list = ""
			for (i = 1; i <= nf; i++) {
				name = trim(f[i])
				if (name != "") list = list (list == "" ? "" : " ") name
			}
			printf "%s\t%s\t%s\n", event, level, list
		}
	' "$SECURITY_CATALOG")

	if [ "${#catalog[@]}" -eq 0 ]; then
		printf 'error: %s: parsed no event from %s\n' "$id" "$SECURITY_CATALOG" >&2
		return 1
	fi

	# obs-006 extracts every security-target macro invocation.
	matches="$(scan_json "$id" src)" || return 1

	while IFS=$'\t' read -r file line b64; do
		[ -n "$b64" ] || continue
		# `@tsv` escapes the macro's newlines, so the body travels base64.
		text="$(printf '%s' "$b64" | base64 -d)"
		sites=$((sites + 1))

		level="${text%%!*}"
		level="${level//[[:space:]]/}"
		event=""
		if [[ $text =~ event[[:space:]]*=[[:space:]]*\"([A-Za-z0-9_]+)\" ]]; then
			event="${BASH_REMATCH[1]}"
		fi

		# A field is a named entry in the macro body: `<name> = <expr>` or the shorthand `<name>`.
		body="${text#*(}"
		body="${body%)*}"
		body="$(printf '%s' "$body" | sed -E \
			-e 's/target[[:space:]]*:[[:space:]]*"security"[[:space:]]*,?//g' \
			-e 's/event[[:space:]]*=[[:space:]]*"[A-Za-z0-9_]+"[[:space:]]*,?//g' \
			-e 's/"[^"]*"[[:space:]]*$//' \
			-e 's/,/\n/g')"
		field_names=()
		while IFS= read -r entry; do
			entry="${entry#"${entry%%[![:space:]]*}"}"
			entry="${entry%"${entry##*[![:space:]]}"}"
			[ -n "$entry" ] || continue
			case "$entry" in
			'"'*) continue ;;
			esac
			if [[ $entry =~ ^([a-z_][a-z0-9_]*)[[:space:]]*= ]]; then
				field_names+=("${BASH_REMATCH[1]}")
			elif [[ $entry =~ ^([a-z_][a-z0-9_]*)$ ]]; then
				field_names+=("$entry")
			fi
		done <<<"$body"
		mapfile -t field_names < <(printf '%s\n' "${field_names[@]}" | LC_ALL=C sort -u)
		fields="${field_names[*]}"

		if [ -z "${catalog[$event]+set}" ]; then
			findings+=("$id: $file:$line: emitted event $event is not in the catalog")
			continue
		fi
		seen["$event"]=1
		expected="${catalog[$event]}"
		exp_level="${expected%%|*}"
		read -ra expected_field_names <<<"${expected#*|}"
		mapfile -t field_names < <(printf '%s\n' "${expected_field_names[@]}" | LC_ALL=C sort -u)
		exp_fields="${field_names[*]}"
		if [ "$level" != "$exp_level" ]; then
			findings+=("$id: $file:$line: $event must be emitted at $exp_level, not $level")
		fi
		if [ "$fields" != "$exp_fields" ]; then
			findings+=("$id: $file:$line: $event must carry fields [$exp_fields], not [$fields]")
		fi
	done < <(printf '%s\n' "$matches" |
		jq -r 'select(.text != null) |
			[.file, ((.range.start.line + 1) | tostring), (.text | @base64)] | @tsv')

	if [ "$sites" -eq 0 ]; then
		printf 'error: %s: extracted no security-target emission from src\n' "$id" >&2
		return 1
	fi

	# Completeness: every catalogued event has an emission site.
	for event in "${!seen[@]}"; do
		if [ "${seen[$event]}" -eq 0 ]; then
			findings+=("$id: emitted: catalogued event $event is never emitted")
		fi
	done

	if [ "${#findings[@]}" -eq 0 ]; then
		return 0
	fi
	printf '%s\n' "${findings[@]}" | LC_ALL=C sort >&2
	return 1
}

check_obs_007() {
	local id="OBS-007"
	local domain="src/lib/domain/model/configuration.rs"
	local infra="src/lib/infrastructure/logging.rs"
	local matches result=0

	if [ ! -f "$domain" ] || [ ! -f "$infra" ]; then
		printf 'error: %s: missing %s or %s\n' "$id" "$domain" "$infra" >&2
		return 1
	fi

	# obs-007 extracts the guards and the floor that keep a catalog event from being suppressed; the per-file placement and the pinned values are asserted here because an ast-grep rule cannot assert a conjunction of constructs across two files and two functions.
	matches="$(scan_json "$id" src)" || return 1

	if ! printf '%s\n' "$matches" | jq -e -s --arg f "$domain" \
		'any(.[]; .file == $f and .metaVariables.single.DISABLING_LEVEL != null)' >/dev/null; then
		printf 'error: %s: Logging::try_new must reject off/none as a whole-level value\n' "$id" >&2
		result=1
	fi
	if ! printf '%s\n' "$matches" | jq -e -s --arg f "$domain" \
		'any(.[]; .file == $f and .metaVariables.single.SECURITY_DIRECTIVES != null)' >/dev/null; then
		printf 'error: %s: Logging::try_new must reject a directive that targets the security target\n' "$id" >&2
		result=1
	fi
	if ! printf '%s\n' "$matches" | jq -e -s --arg f "$domain" \
		'any(.[]; .file == $f and (.text | test("^const SECURITY_TARGET: &str = \"security\";$") or test("^pub const SECURITY_TARGET: &str = \"security\";$")))' >/dev/null; then
		printf 'error: %s: the reserved security target constant must be "security"\n' "$id" >&2
		result=1
	fi
	if ! printf '%s\n' "$matches" | jq -e -s --arg f "$infra" \
		'any(.[]; .file == $f and (.text | test("^const SECURITY_FLOOR: &str = \"security=debug\";$")))' >/dev/null; then
		printf 'error: %s: the security floor constant must be "security=debug"\n' "$id" >&2
		result=1
	fi
	if ! printf '%s\n' "$matches" | jq -e -s --arg f "$infra" \
		'any(.[]; .file == $f and (.text | test("^format!")))' >/dev/null; then
		printf 'error: %s: logging::setup must append the security floor to the filter\n' "$id" >&2
		result=1
	fi

	return "$result"
}

# check_obs_008 — an adapter that hands caller-supplied content to an external native parser restricts its protocols to an explicit allow-list, bounds the child's wall clock and output, and records the residual isolation gap (TechnicalDesign.md § 9, OBS-008; detail § 8).
check_obs_008() {
	local id="OBS-008"
	local infra="src/lib/infrastructure"
	local proto whitelist issue file found_issue count=0 result=0
	local -a allowed_protocols=()
	local -A is_allowed=()
	local -a issues=()
	local -A is_issue=()

	config_list "$id" allowed_protocols allowed_protocols || return 2
	for proto in "${allowed_protocols[@]}"; do
		is_allowed["$proto"]=1
	done

	# The tracked end-state issues that record the residual isolation gap are read from the rulebook § 8 detail, so the check hard-codes none.
	while IFS= read -r issue; do
		[ -n "$issue" ] || continue
		issues+=("$issue")
		is_issue["$issue"]=1
	done < <(awk '
		/^### 8\. External parsers on untrusted input/ { in_detail = 1; next }
		in_detail && (/^##[^#]/ || /^---/) { in_detail = 0 }
		in_detail {
			while (match($0, /https:\/\/github\.com\/Mnemorium\/mnemorium\/issues\/[0-9]+/)) {
				print substr($0, RSTART, RLENGTH)
				$0 = substr($0, RSTART + RLENGTH)
			}
		}
	' "$RULEBOOK")
	if [ "${#issues[@]}" -eq 0 ]; then
		printf 'error: %s: %s § 8 names no tracking issue for the residual isolation gap\n' \
			"$id" "$RULEBOOK" >&2
		return 1
	fi

	need_dir "$id" "$infra" || return 1

	# An adapter that hands caller-supplied content to an external native parser spawns a child process, so it imports a `process` module; every such file under the infrastructure layer is an external-parser adapter.
	while IFS= read -r file; do
		[ -n "$file" ] || continue
		count=$((count + 1))

		# Clause 1 — an explicit protocol allow-list.
		whitelist="$(awk '
			{
				line = $0
				while (match(line, /"[^"]*"/)) {
					token = substr(line, RSTART + 1, RLENGTH - 2)
					if (want) { print token; exit }
					if (token == "-protocol_whitelist") want = 1
					line = substr(line, RSTART + RLENGTH)
				}
			}
		' "$file")"
		if [ -z "$whitelist" ]; then
			printf 'error: %s: %s: external parser is invoked without an explicit -protocol_whitelist allow-list\n' \
				"$id" "$file" >&2
			result=1
		else
			while IFS= read -r proto; do
				[ -n "$proto" ] || continue
				if [ -z "${is_allowed[$proto]+set}" ]; then
					printf 'error: %s: %s: protocol %s is not on the explicit allow-list\n' \
						"$id" "$file" "$proto" >&2
					result=1
				fi
			done < <(printf '%s\n' "$whitelist" | tr ',' '\n')
		fi

		# Clause 2 — the child's wall clock is bounded.
		if ! grep -qE '(^|[^A-Za-z0-9_])timeout\(' "$file" ||
			! grep -qF 'kill_on_drop(true)' "$file"; then
			printf 'error: %s: %s: the external parser is not bounded by a wall clock (timeout + kill_on_drop)\n' \
				"$id" "$file" >&2
			result=1
		fi

		# Clause 3 — the child's output is bounded.
		if ! grep -qE '\.take\(' "$file"; then
			printf 'error: %s: %s: the external parser standard output is not capped\n' \
				"$id" "$file" >&2
			result=1
		fi

		# Clause 4 — the residual isolation gap is recorded.
		found_issue=0
		while IFS= read -r url; do
			[ -n "$url" ] || continue
			if [ -n "${is_issue[$url]+set}" ]; then
				found_issue=1
			fi
		done < <(grep -oE 'https://github\.com/Mnemorium/mnemorium/issues/[0-9]+' "$file")
		if [ "$found_issue" -eq 0 ]; then
			printf 'error: %s: %s: the residual isolation gap is not recorded; cite a tracking issue named in %s § 8\n' \
				"$id" "$file" "$RULEBOOK" >&2
			result=1
		fi
	done < <(grep -rlE '^use (std|tokio)::process' "$infra" --include='*.rs' | sort)

	if [ "$count" -eq 0 ]; then
		printf 'error: %s: found no external-parser adapter under %s\n' "$id" "$infra" >&2
		return 1
	fi

	return "$result"
}

# check_test_022 — every application use-case test module covers a dependency failure (TEST-022): at least one test configures a mocked outbound port to return an error.
check_test_022() {
	local id="TEST-022"
	local target="src/lib/application/use_case"
	local matches file result=0
	local -A covered=()

	need_dir "$id" "$target" || return 1

	# test-022 extracts every mock expectation configured to return an error — a `.returning(...)`/`.return_once(...)` whose arguments yield `Err(...)`.
	matches="$(scan_json "$id" "$target")" || return 1

	while IFS= read -r file; do
		[ -n "$file" ] || continue
		covered["$file"]=1
	done < <(printf '%s\n' "$matches" | jq -r '.file')

	# Every use-case file whose test module drives it through a mock must cover a dependency failure.
	while IFS= read -r file; do
		[ -n "$file" ] || continue
		if [ -z "${covered[$file]+set}" ]; then
			printf 'error: %s: %s: test module covers no dependency failure; configure a mocked port to return an error\n' \
				"$id" "$file" >&2
			result=1
		fi
	done < <(grep -rl --include='*.rs' 'Mock' "$target" | sort)

	return "$result"
}

# check_test_024 — a domain service has its own inline unit test module (TEST-024).
check_test_024() {
	local id="TEST-024"
	local service_dir="src/lib/domain/service"
	local matches file found=0 result=0
	local -A has_test_module=()

	need_dir "$id" "$service_dir" || return 1

	matches="$(scan_json "$id" "$service_dir")" || return 1

	# Every service file that carries its own inline test module.
	while IFS= read -r file; do
		[ -n "$file" ] || continue
		has_test_module["$file"]=1
	done < <(printf '%s\n' "$matches" | jq -r '.file')

	# Every domain service must appear above; a file absent from the map has no dedicated test module of its own.
	while IFS= read -r file; do
		[ -n "$file" ] || continue
		found=$((found + 1))
		if [ -z "${has_test_module[$file]+set}" ]; then
			printf 'error: %s: %s: domain service has no dedicated unit test module; declare an inline #[cfg(test)] mod tests\n' \
				"$id" "$file" >&2
			result=1
		fi
	done < <(find "$service_dir" -maxdepth 1 -name '*.rs' | sort)

	if [ "$found" -eq 0 ]; then
		printf 'error: %s: no domain service found under %s\n' "$id" "$service_dir" >&2
		return 1
	fi

	return "$result"
}

check_test_025() {
	local id="TEST-025"
	local service_dir="src/lib/domain/service"
	local matches file variant test_line enum_count=0 result=0
	local -A test_body=()

	need_dir "$id" "$service_dir" || return 1

	# test-025 extracts each domain service's error-enum variants — the business rules the service enforces. The test module's text is read here because an ast-grep rule cannot read a region of the file it matched in.
	matches="$(scan_json "$id" "$service_dir")" || return 1
	require_matches "$id" "domain service from $service_dir" "$matches" || return 1

	# Each error variant is one business rule; it must be named in the service's own `#[cfg(test)]` module.
	while IFS=$'\t' read -r file variant; do
		[ -n "$variant" ] || continue
		variant="${variant%%[!A-Za-z0-9_]*}"
		enum_count=$((enum_count + 1))
		if [ -z "${test_body[$file]+set}" ]; then
			test_line="$(grep -nE '^[[:space:]]*#\[cfg\(test\)\]' -- "$file" | tail -n 1 | cut -d: -f1)"
			if [ -n "$test_line" ]; then
				test_body["$file"]="$(tail -n +"$test_line" -- "$file")"
			else
				test_body["$file"]=""
			fi
		fi
		if ! grep -qwF -- "$variant" <<<"${test_body[$file]}"; then
			printf 'error: %s: %s: business rule %s is not covered by the service test module; assert the error it encodes\n' \
				"$id" "$file" "$variant" >&2
			result=1
		fi
	done < <(printf '%s\n' "$matches" |
		jq -r 'select(.metaVariables.single.VARIANT != null) | [.file, .metaVariables.single.VARIANT.text] | @tsv')

	# An empty variant set means the extraction moved, not that the rule holds.
	if [ "$enum_count" -eq 0 ]; then
		printf 'error: %s: extracted no service error variant from %s\n' "$id" "$service_dir" >&2
		return 1
	fi

	return "$result"
}

# check_test_026 — a domain service is pure, so its tests need no doubles (TEST-026).
check_test_026() { need_dir "TEST-026" "src/lib/domain/service" && scan_short TEST-026 "src/lib/domain/service"; }

# check_test_027 — integration tests exercise the outbound port adapters (TEST-027): every repository (SQLite) and configuration-source adapter carries its inline `#[cfg(test)] mod tests { ... }`, the module the integration test lives in (TEST-028).
check_test_027() {
	local id="TEST-027"
	local pattern file matches found=0 result=0
	local -a surfaces=()
	local -a files=()

	# The rule names the families, not the paths: the repository (SQLite) and the configuration source are transcribed as globs in rule_enforcer.yaml.
	config_list "$id" adapter_surfaces surfaces || return 2

	for pattern in "${surfaces[@]}"; do
		mapfile -t files < <(compgen -G "$pattern" || true)
		for file in "${files[@]}"; do
			[ -f "$file" ] || continue
			# A module that holds no code at all (blank lines and comments only) declares no adapter: there is nothing to exercise yet.
			if ! grep -qE '^[^/[:space:]]' "$file"; then
				continue
			fi
			found=$((found + 1))
			matches="$(scan_json "$id" "$file")" || return 1
			if [ -z "$matches" ]; then
				printf 'error: %s: %s: outbound port adapter has no inline #[cfg(test)] test module; add its integration test to this file\n' \
					"$id" "$file" >&2
				result=1
			fi
		done
	done

	if [ "$found" -eq 0 ]; then
		printf 'error: %s: extracted no outbound port adapter from the declared surfaces\n' "$id" >&2
		return 1
	fi

	return "$result"
}

# check_test_028 — an integration test module lives in the same file as the code under test (TEST-028).
check_test_028() { need_dir "TEST-028" "src/lib/infrastructure/outbound" && scan_short TEST-028 src; }

# check_test_033 — the SQLite repository is exercised against an in-memory database, one `:memory:` connection per test so each test runs against a fresh database (TEST-033). The surfaces come from rule_enforcer.yaml (TEST-033.surfaces): the adapter family directory and the module root that holds the fixtures its tests share.
check_test_033() {
	local id="TEST-033"
	local matches file line arg helper result=0 modules=0 surface
	local -a surfaces=()
	local -A in_memory=()

	config_list "$id" surfaces surfaces || return 2
	for surface in "${surfaces[@]}"; do
		if [ ! -e "$surface" ]; then
			printf 'error: %s: configured surface %s does not exist\n' \
				"$id" "$surface" >&2
			return 1
		fi
	done

	matches="$(scan_json "$id" src)" || return 1

	while IFS=$'\t' read -r file line arg helper; do
		[ -n "$file" ] || continue
		if [ "$arg" != '"sqlite::memory:"' ]; then
			printf 'error: %s: %s:%s: test connects to %s; the SQLite repository must use an in-memory database (:memory:)\n' \
				"$id" "$file" "$line" "${arg:-none}" >&2
			result=1
			continue
		fi
		if [ -z "$helper" ]; then
			printf 'error: %s: %s:%s: the :memory: connection is created outside a function; each test must open its own connection so it runs against a fresh database\n' \
				"$id" "$file" "$line" >&2
			result=1
			continue
		fi
		in_memory["$file"]=1
	done < <(printf '%s\n' "$matches" | jq -r \
		'[.file, ((.range.start.line + 1) | tostring),
		 (.metaVariables.single.ARG.text // ""),
		 (.metaVariables.single.HELPER.text // "")] | @tsv')

	# Every test module on a configured surface that builds a SQLite pool must open an in-memory connection; a module with none runs against an on-disk file.
	while IFS= read -r file; do
		[ -n "$file" ] || continue
		grep -qE 'SqlitePool|SqlitePoolOptions|init_db|sqlx::migrate!' "$file" || continue
		modules=$((modules + 1))
		if [ -z "${in_memory[$file]+set}" ]; then
			printf 'error: %s: %s: SQLite test module opens no :memory: connection; its datastore tests must run against a fresh in-memory database\n' \
				"$id" "$file" >&2
			result=1
		fi
	done < <(grep -rl '#\[cfg(test)\]' "${surfaces[@]}" --include='*.rs' | sort)

	if [ "$modules" -eq 0 ]; then
		printf 'error: %s: extracted no SQLite test module from %s\n' "$id" "${surfaces[*]}" >&2
		return 1
	fi

	return "$result"
}

# check_test_034 — a SQLite repository integration test caps its in-memory pool at one connection (TEST-034).
check_test_034() {
	need_dir "TEST-034" "src/lib/infrastructure/outbound/sqlx" || return 1
	need_file "TEST-034" "src/lib/infrastructure/outbound/sqlx.rs" || return 1
	scan_short TEST-034 "src/lib/infrastructure/outbound/sqlx" "src/lib/infrastructure/outbound/sqlx.rs"
}

# check_test_035 — an external-service test stubs the service with `wiremock` and loads its canned responses from golden files (TEST-035).
check_test_035() {
	local id="TEST-035"
	local surface="src/lib/infrastructure/outbound"
	local file matches kind line text stubbed result=0

	need_dir "$id" "$surface" || return 1

	while IFS= read -r file; do
		[ -n "$file" ] || continue

		matches="$(scan_json "$id" "$file")" || return 1

		stubbed=0
		if [ -n "$matches" ]; then
			while IFS=$'\t' read -r kind line text; do
				[ -n "$kind" ] || continue
				if [ "$kind" = "inline" ]; then
					printf 'error: %s: %s:%s: canned response is inline; load it from a golden file (found: %s)\n' \
						"$id" "$file" "$line" "$text" >&2
					result=1
				else
					stubbed=1
				fi
			done < <(printf '%s\n' "$matches" | jq -r '
				[(if .metaVariables.single.INLINE then "inline" else "stub" end),
				 ((.range.start.line + 1) | tostring),
				 (.metaVariables.single.INLINE.text // "" | gsub("\\s+"; " "))] | @tsv')
		fi

		if [ "$stubbed" -eq 0 ]; then
			printf 'error: %s: %s: external-service test does not stub the service with wiremock; start a MockServer\n' \
				"$id" "$file" >&2
			result=1
		fi
	done < <(grep -rl 'ExternalServiceError' --include='*.rs' "$surface" 2>/dev/null | sort)

	return "$result"
}

# check_test_037 — an external-service test module lives in the same file as the client under test (TEST-037).
check_test_037() {
	local surface="src/lib/infrastructure/outbound"
	local file result=0

	need_dir "TEST-037" "$surface" || return 1

	while IFS= read -r file; do
		[ -n "$file" ] || continue
		scan_short TEST-037 "$file" || result=1
	done < <(grep -rl 'ExternalServiceError' --include='*.rs' "$surface" 2>/dev/null | sort)

	return "$result"
}

# check_test_044 — a helper a test module shares lives in an inline, #[cfg(test)]-gated mod test_helpers, declared once per root file: crate-wide helpers in src/lib/lib.rs, helpers shared only by the descendants of one module in that module's own root (rule_enforcer.yaml, TEST-044.module_scoped_helper_roots). A separate helper file or module is forbidden.
check_test_044() {
	local id="TEST-044"
	local module="src/lib/lib.rs"
	local src_dir="src"
	local file line inline gated root allowed count_value result=0
	local -a files=() roots=() allowed_roots=()
	local -A counts=()

	need_dir "$id" "$src_dir" || return 1
	need_file "$id" "$module" || return 1
	config_list "$id" module_scoped_helper_roots roots || return 2

	# An allowlist entry that rots is an error: every configured root must exist.
	allowed_roots=("$module" "${roots[@]}")
	for root in "${allowed_roots[@]}"; do
		if [ ! -f "$root" ]; then
			printf 'error: %s: configured helper root %s does not exist\n' \
				"$id" "$root" >&2
			result=1
		fi
	done
	[ "$result" -eq 0 ] || return 1

	# Clause A: no separate helper file anywhere under src/ — the named failure mode is a `test_helper.rs` beside the code under test, which is the file form of the helper module.
	while IFS= read -r file; do
		[ -n "$file" ] || continue
		printf 'error: %s: %s is a separate test-helper file; add shared helpers to the single #[cfg(test)] mod test_helpers in %s\n' \
			"$id" "$file" "$module" >&2
		result=1
	done < <(find "$src_dir" \( -name 'test_helper.rs' -o -name 'test_helpers.rs' \) | sort)

	# Clause B: every `mod test_helper`/`mod test_helpers` declaration, with the file and line that hold it, whether it is inline (has a body) and whether a `#[cfg(test)]` attribute gates it.
	mapfile -t files < <(find "$src_dir" -name '*.rs' | sort)
	if [ "${#files[@]}" -eq 0 ]; then
		printf 'error: %s: no Rust file under %s\n' "$id" "$src_dir" >&2
		return 1
	fi
	while IFS=$'\t' read -r file line inline gated; do
		[ -n "$file" ] || continue
		allowed=0
		for root in "${allowed_roots[@]}"; do
			if [ "$file" = "$root" ]; then
				allowed=1
			fi
		done
		if [ "$allowed" -eq 0 ]; then
			printf 'error: %s: %s:%s: test helpers must live only in the #[cfg(test)] mod test_helpers of %s or of a module root listed under TEST-044.module_scoped_helper_roots\n' \
				"$id" "$file" "$line" "$module" >&2
			result=1
			continue
		fi
		count_value="${counts["$file"]:-0}"
		counts["$file"]=$((count_value + 1))
		if [ "$inline" != "inline" ]; then
			printf 'error: %s: %s:%s: mod test_helpers must be declared inline; a file module (mod test_helpers;) is a separate helper file\n' \
				"$id" "$file" "$line" >&2
			result=1
		fi
		if [ "$gated" != "gated" ]; then
			printf 'error: %s: %s:%s: mod test_helpers must be gated by #[cfg(test)]\n' \
				"$id" "$file" "$line" >&2
			result=1
		fi
	done < <(awk '
			function is_helper(line,   t) {
				t = line
				sub(/^[[:space:]]*/, "", t)
				return t ~ /^(pub([[:space:]]*\([^)]*\))?[[:space:]]+)?mod[[:space:]]+test_helpers?([[:space:];{]|$)/
			}
			FNR == 1 { attrs = ""; attr_depth = 0 }
			attr_depth > 0 || /^[[:space:]]*#!?\[/ {
				attrs = attrs "\n" $0
				line = $0; opens = gsub(/\[/, "", line)
				line = $0; closes = gsub(/\]/, "", line)
				attr_depth += opens - closes
				if (attr_depth < 0) attr_depth = 0
				next
			}
			/^[[:space:]]*$/ || /^[[:space:]]*\/\// { next }
			{
				if (is_helper($0)) {
					code = $0
					sub(/\/\/.*$/, "", code)
					gated = (attrs ~ /cfg\([^)]*test/) ? "gated" : "ungated"
					inline = (code ~ /\{/) ? "inline" : "file"
					printf "%s\t%d\t%s\t%s\n", FILENAME, FNR, inline, gated
				}
				attrs = ""
				next
			}
		' "${files[@]}")

	# Each allowed root declares exactly one such module: the crate-wide helpers
	# in the crate root, and the module-scoped helpers beside their descendants.
	for root in "${allowed_roots[@]}"; do
		count_value="${counts["$root"]:-0}"
		if [ "$count_value" -ne 1 ]; then
			printf 'error: %s: %s declares %s mod test_helpers declarations; the root must declare exactly one\n' \
				"$id" "$root" "$count_value" >&2
			result=1
		fi
	done

	return "$result"
}

# check_test_046 — a production factory struct has no dedicated test of its own (TEST-046): factories only wire use cases, adapters and transactions, so the assembled parts are tested where the behavior lives. test-046 matches a test construct — a `#[cfg(test)]`/`#[cfg_attr(test, ...)]` attribute, a `#[test]` (or `#[<path>::test]`), a `mod test`/`mod tests`, or a `mockall`/`automock` name.
check_test_046() {
	need_dir "TEST-046" "src/lib/infrastructure/use_case_factory" || return 1
	need_file "TEST-046" "src/lib/infrastructure/outbound/sqlx/unit_of_work.rs" || return 1
	scan_short TEST-046 "src/lib/infrastructure/use_case_factory" "src/lib/infrastructure/outbound/sqlx/unit_of_work.rs"
}

# check_sty_rust_091 — every REST handler is annotated with `#[utoipa::path(...)]` (STY-RUST-091).
check_sty_rust_091() { need_dir "STY-RUST-091" "src/lib/infrastructure/inbound/rest/handler" && scan_short STY-RUST-091 "src/lib/infrastructure/inbound/rest/handler"; }

# check_sty_rust_092 — the document-scoped members are aggregated in one struct deriving `utoipa::OpenApi`, while `utoipa-axum` collects each registered route's path item and schemas (TechnicalDesign.md § API, STY-RUST-092). sty-rust-092 extracts that struct and its `#[openapi(...)]` attribute; the clause and uniqueness decisions happen here because an ast-grep rule cannot assert sub-blocks inside one attribute, nor count declarations.
check_sty_rust_092() {
	local id="STY-RUST-092"
	local surface="src"
	local matches aggregators aggregator_count file text result=0
	local -A aggregator_file=()
	local -A openapi_attr=()

	need_dir "$id" "$surface" || return 1

	matches="$(scan_json "$id" "$surface")" || return 1

	aggregators="$(printf '%s\n' "$matches" |
		jq -c 'select(.metaVariables.single.AGGREGATOR != null)')"
	aggregator_count="$(printf '%s\n' "$aggregators" | grep -c .)"
	if [ "$aggregator_count" -eq 0 ]; then
		printf 'error: %s: no struct derives utoipa::OpenApi to aggregate the document-scoped members\n' \
			"$id" >&2
		return 1
	fi
	if [ "$aggregator_count" -ne 1 ]; then
		printf 'error: %s: expected exactly one struct deriving utoipa::OpenApi, found %s\n' \
			"$id" "$aggregator_count" >&2
		result=1
	fi

	while IFS= read -r file; do
		[ -n "$file" ] || continue
		aggregator_file["$file"]=1
	done < <(printf '%s\n' "$aggregators" | jq -r '.file')

	while IFS=$'\t' read -r file text; do
		[ -n "$file" ] || continue
		openapi_attr["$file"]="$text"
	done < <(printf '%s\n' "$matches" |
		jq -r 'select(.metaVariables.single.AGGREGATOR == null) |
			[.file, (.text | gsub("\\s+"; " "))] | @tsv')

	for file in "${!aggregator_file[@]}"; do
		text="${openapi_attr[$file]:-}"
		if [ -z "$text" ]; then
			printf 'error: %s: %s: the utoipa::OpenApi aggregator carries no #[openapi(...)] attribute\n' \
				"$id" "$file" >&2
			result=1
			continue
		fi
		for clause in 'tags(' 'modifiers('; do
			if [[ $text != *"$clause"* ]]; then
				printf 'error: %s: %s: #[openapi(...)] aggregates no %s clause\n' \
					"$id" "$file" "$clause" >&2
				result=1
			fi
		done
		for clause in 'paths(' 'components(schemas('; do
			if [[ $text == *"$clause"* ]]; then
				printf 'error: %s: %s: #[openapi(...)] must not declare %s; utoipa-axum collects the path items and schemas from the registered routes\n' \
					"$id" "$file" "$clause" >&2
				result=1
			fi
		done
	done

	return "$result"
}

check_sty_rust_093() {
	local id="STY-RUST-093"
	local handler_dir="src/lib/infrastructure/inbound/rest/handler"
	local matches file line value result=0
	local -A seen=()

	need_dir "$id" "$handler_dir" || return 1

	# sty-rust-093 extracts each `#[utoipa::path(...)]` attribute of the handler tree; presence and uniqueness of its operation_id are compared here because an ast-grep rule cannot relate two matches.
	matches="$(scan_json "$id" "$handler_dir")" || return 1
	require_matches "$id" "#[utoipa::path] attribute from $handler_dir" "$matches" || return 1

	while IFS=$'\t' read -r file line value; do
		[ -n "$file" ] || continue
		if [ -z "$value" ]; then
			printf 'error: %s: %s:%s: #[utoipa::path] must declare a non-empty operation_id\n' \
				"$id" "$file" "$line" >&2
			result=1
			continue
		fi
		if [ -n "${seen[$value]+set}" ]; then
			printf 'error: %s: %s:%s: operation_id "%s" is already declared at %s\n' \
				"$id" "$file" "$line" "$value" "${seen[$value]}" >&2
			result=1
			continue
		fi
		seen["$value"]="${file}:${line}"
	done < <(printf '%s\n' "$matches" |
		jq -r '[.file, ((.range.start.line + 1) | tostring),
			(.text | gsub("\\s+"; " ") |
				capture("operation_id *= *\"(?<op>[^\"]*)\"")? | .op // "")] | @tsv')

	return "$result"
}

# check_sty_rust_094 — every endpoint handler's `#[utoipa::path(...)]` declares the HTTP method (`get`/`post`/`put`/`patch`/`delete`) as the bare method token (TechnicalDesign.md STY-RUST-094).
check_sty_rust_094() { need_dir "STY-RUST-094" "src/lib/infrastructure/inbound/rest/handler" && scan_short STY-RUST-094 "src/lib/infrastructure/inbound/rest/handler"; }

# check_sty_rust_095 — every endpoint handler annotation declares `path`, the route of the endpoint (STY-RUST-095).
check_sty_rust_095() { need_dir "STY-RUST-095" "src/lib/infrastructure/inbound/rest/handler" && scan_short STY-RUST-095 "src/lib/infrastructure/inbound/rest/handler"; }

# check_sty_rust_096 — every endpoint's `#[utoipa::path]` attribute declares `tag`, the bounded context the endpoint belongs to (STY-RUST-096).
check_sty_rust_096() {
	local id="STY-RUST-096"
	local handler_dir="src/lib/infrastructure/inbound/rest/handler"
	local matches file text tag rel expected result=0

	need_dir "$id" "$handler_dir" || return 1

	# sty-rust-096 extracts each endpoint's `#[utoipa::path]` attribute; the attribute text carries the declared keys.
	matches="$(scan_json "$id" "$handler_dir")" || return 1
	require_matches "$id" "endpoint from $handler_dir" "$matches" || return 1

	while IFS=$'\t' read -r file text; do
		[ -n "$file" ] || continue

		# The `tag` key is matched at a key boundary (start of the collapsed attribute, `(` or `,`) so a literal `tag` inside a description is not mistaken for the key.
		tag="$(printf '%s\n' "$text" |
			grep -oE '(^|[(,][[:space:]]*)tag[[:space:]]*=[[:space:]]*"[^"]*"' |
			head -n1 | sed -E 's/.*"([^"]*)"$/\1/')"

		# The endpoint's bounded context is its folder; a file directly under the handler tree is the system-level endpoint and carries `system`.
		rel="${file#"$handler_dir"/}"
		case "$rel" in
		*/*) expected="${rel%%/*}" ;;
		*) expected="system" ;;
		esac

		if [ -z "$tag" ]; then
			printf 'error: %s: %s: endpoint declares no tag; declare tag = "%s" (its bounded context) or tag = "system"\n' \
				"$id" "$file" "$expected" >&2
			result=1
		elif [ "$tag" != "$expected" ]; then
			printf 'error: %s: %s: tag "%s" is not the endpoint'"'"'s bounded context; expected "%s"\n' \
				"$id" "$file" "$tag" "$expected" >&2
			result=1
		fi
	done < <(printf '%s\n' "$matches" |
		jq -r '[.file, (.text | gsub("\\s+"; " "))] | @tsv')

	return "$result"
}

# check_sty_rust_097 — an endpoint whose handler extracts a request body declares `request_body` in its `#[utoipa::path(...)]` annotation (TechnicalDesign.md § API, STY-RUST-097).
check_sty_rust_097() { need_dir "STY-RUST-097" "src/lib/infrastructure/inbound/rest/handler" && scan_short STY-RUST-097 "src/lib/infrastructure/inbound/rest/handler"; }

# check_sty_rust_098 — an endpoint that carries a path, query, header or cookie parameter declares it in `params(...)` inside its `#[utoipa::path(...)]` (TechnicalDesign.md § API, STY-RUST-098). sty-rust-098 matches a `#[utoipa::path]` annotation that omits `params(...)` while the route template names a path parameter (`{name}`) or the handler signature extracts one through `Path`/`Query`/`HeaderMap`/`TypedHeader`/`Cookie`.
check_sty_rust_098() { need_dir "STY-RUST-098" "src/lib/infrastructure/inbound/rest/handler" && scan_short STY-RUST-098 "src/lib/infrastructure/inbound/rest/handler"; }

# check_sty_rust_099 — every endpoint handler annotation declares `responses(...)` with at least one status row and at most one row per status code (TechnicalDesign.md § API, STY-RUST-099). sty-rust-099 extracts each `#[utoipa::path(...)]` attribute of the handler tree; the presence of `responses(...)` and the one-row-per-status-code comparison happen here because an ast-grep rule cannot relate two matches inside one attribute token tree.
check_sty_rust_099() {
	local id="STY-RUST-099"
	local handler_dir="src/lib/infrastructure/inbound/rest/handler"
	local matches file line block body statuses dups result=0

	need_dir "$id" "$handler_dir" || return 1

	matches="$(scan_json "$id" "$handler_dir")" || return 1
	require_matches "$id" "#[utoipa::path] attribute from $handler_dir" "$matches" || return 1

	while IFS=$'\t' read -r file line block; do
		[ -n "$file" ] || continue
		if ! printf '%s' "$block" | grep -qE '\bresponses\s*\('; then
			printf 'error: %s: %s:%s: #[utoipa::path] must declare responses(...) with every possible response\n' \
				"$id" "$file" "$line" >&2
			result=1
			continue
		fi
		# The argument of `responses(...)`, string literals left intact and their parentheses (a description such as "note (draft)") counted as text, not structure.
		body="$(printf '%s\n' "$block" | awk '
			{
				line = $0
				pos = index(line, "responses(")
				if (pos == 0) next
				rest = substr(line, pos + length("responses("))
				n = length(rest)
				depth = 1
				in_string = 0
				out = ""
				for (i = 1; i <= n; i++) {
					c = substr(rest, i, 1)
					if (in_string) {
						out = out c
						if (c == "\\") { i++; out = out substr(rest, i, 1); continue }
						if (c == "\"") in_string = 0
						continue
					}
					if (c == "\"") { in_string = 1; out = out c; continue }
					if (c == "(") depth++
					if (c == ")") { depth--; if (depth == 0) break }
					out = out c
				}
				printf "%s\n", out
			}
		')"
		statuses="$({
			# Quoted status codes: `status = "200"`.
			printf '%s\n' "$body" |
				grep -oE 'status[[:space:]]*=[[:space:]]*"[^"]*"' |
				sed -E 's/status[[:space:]]*=[[:space:]]*//; s/^"//; s/"$//'
			# Bare status codes, with every string literal blanked so prose ("description = \"status = OK\"") cannot look like a row.
			printf '%s\n' "$body" |
				sed -E 's/"[^"]*"/#/g' |
				grep -oE 'status[[:space:]]*=[[:space:]]*[0-9A-Za-z_]+' |
				sed -E 's/status[[:space:]]*=[[:space:]]*//'
		} | grep -v '^$')"
		if [ -z "$statuses" ]; then
			printf 'error: %s: %s:%s: responses(...) declares no status row\n' \
				"$id" "$file" "$line" >&2
			result=1
			continue
		fi
		dups="$(printf '%s\n' "$statuses" | sort | uniq -d | paste -sd, -)"
		if [ -n "$dups" ]; then
			printf 'error: %s: %s:%s: responses(...) declares more than one row for status code(s): %s\n' \
				"$id" "$file" "$line" "$dups" >&2
			result=1
		fi
	done < <(printf '%s\n' "$matches" |
		jq -r '[.file, ((.range.start.line + 1) | tostring),
			(.text | gsub("\\s+"; " "))] | @tsv')

	return "$result"
}

# check_sty_rust_100 — every operation declares its security requirement (STY-RUST-100). sty-rust-100 reports an `#[utoipa::path(...)]` attribute whose `security` is absent or is not one of the two sanctioned requirements.
check_sty_rust_100() { need_dir "STY-RUST-100" "src/lib/infrastructure/inbound/rest/handler" && scan_short STY-RUST-100 "src/lib/infrastructure/inbound/rest/handler"; }

# check_sty_rust_101 — every endpoint handler declares `summary`, a one-line human-readable summary, in its `#[utoipa::path(...)]` annotation (TechnicalDesign.md § API, STY-RUST-101). sty-rust-101 matches a `#[utoipa::path]` attribute that carries no top-level `summary` key.
check_sty_rust_101() { need_dir "STY-RUST-101" "src/lib/infrastructure/inbound/rest/handler" && scan_short STY-RUST-101 "src/lib/infrastructure/inbound/rest/handler"; }

# check_sty_rust_102 — every parameter declared as an inline tuple inside `params(...)` in a `#[utoipa::path(...)]` attribute carries `name`, the parameter name as it appears in the URL, header or cookie (TechnicalDesign.md § API, STY-RUST-102). sty-rust-102 matches a parameter tuple whose first element is not a string literal; `params(<IntoParams>)` names its parameters through the struct's fields and is not an inline tuple.
check_sty_rust_102() { need_dir "STY-RUST-102" "src/lib/infrastructure/inbound/rest/handler" && scan_short STY-RUST-102 "src/lib/infrastructure/inbound/rest/handler"; }

# check_sty_rust_103 — every inline parameter declared by a `#[utoipa::path(...)]` annotation names its location (STY-RUST-103).
check_sty_rust_103() {
	local id="STY-RUST-103"
	local handler_dir="src/lib/infrastructure/inbound/rest/handler"
	local matches file line b64 text name location tuples=0 result=0

	need_dir "$id" "$handler_dir" || return 1

	matches="$(scan_json "$id" "$handler_dir")" || return 1
	require_matches "$id" "params(...) declaration from $handler_dir" "$matches" || return 1

	while IFS=$'\t' read -r file line b64; do
		[ -n "$b64" ] || continue
		text="$(printf '%s' "$b64" | base64 -d)"
		while IFS=$'\t' read -r name location; do
			[ -n "$name" ] || continue
			tuples=$((tuples + 1))
			case "$location" in
			Path | Query | Header | Cookie) ;;
			*)
				printf 'error: %s: %s:%s: parameter %s must declare its location as Path, Query, Header or Cookie (found: %s)\n' \
					"$id" "$file" "$line" "$name" "${location:-none}" >&2
				result=1
				;;
			esac
		done < <(printf '%s\n' "$text" | awk '
			function trim(s) { gsub(/^[[:space:]]+|[[:space:]]+$/, "", s); return s }

			# split_top <s> <out> — split on commas outside any nesting or string literal; returns the element count.
			function split_top(s, out,   i, n, c, depth, cur, str, k) {
				n = length(s); depth = 0; cur = ""; str = 0; k = 0
				for (i = 1; i <= n; i++) {
					c = substr(s, i, 1)
					if (str) {
						cur = cur c
						if (c == "\\") { i++; cur = cur substr(s, i, 1) }
						else if (c == "\"") str = 0
						continue
					}
					if (c == "\"") { str = 1; cur = cur c; continue }
					if (c == "(" || c == "[" || c == "{") { depth++; cur = cur c; continue }
					if (c == ")" || c == "]" || c == "}") { depth--; cur = cur c; continue }
					if (c == "," && depth == 0) { k++; out[k] = cur; cur = ""; continue }
					cur = cur c
				}
				k++; out[k] = cur
				return k
			}

			{ text = text $0 "\n" }

			END {
				gsub(/^[[:space:]]+|[[:space:]]+$/, "", text)
				body = substr(text, 2, length(text) - 2)
				n = split_top(body, element)
				for (i = 1; i <= n; i++) {
					el = trim(element[i])
					if (el == "" || substr(el, 1, 1) != "(") continue
					m = split_top(substr(el, 2, length(el) - 2), part)
					name = trim(part[1])
					if (name ~ /^"/) { sub(/^"/, "", name); sub(/".*$/, "", name) }
					location = (m >= 2) ? trim(part[2]) : ""
					printf "%s\t%s\n", name, location
				}
			}
		')
	done < <(printf '%s\n' "$matches" |
		jq -r '[.file, ((.range.start.line + 1) | tostring), (.text | @base64)] | @tsv')

	if [ "$tuples" -eq 0 ]; then
		printf 'error: %s: extracted no inline parameter from %s\n' "$id" "$handler_dir" >&2
		return 1
	fi

	return "$result"
}

# check_sty_rust_104 — an inline parameter in `params(...)` writes its Rust type as `= Type` immediately after the name: the binding is introduced by `=`, never by `:` or a bare element (TechnicalDesign.md § API, STY-RUST-104). sty-rust-104 matches a parameter tuple whose quoted name is followed by anything other than `=` or the element separator, so a type written some other way is reported.
check_sty_rust_104() { need_dir "STY-RUST-104" "src/lib/infrastructure/inbound/rest/handler" && scan_short STY-RUST-104 "src/lib/infrastructure/inbound/rest/handler"; }

check_sty_rust_105() { scan_short STY-RUST-105 src; }

# check_sty_rust_109 — a `request_body(...)` block in a `#[utoipa::path(...)]` annotation declares `content_type`, the media type of the body (TechnicalDesign.md § API, STY-RUST-109). sty-rust-109 matches a request_body token tree that carries no `content_type`; the media type must be read from the request body, never from a `responses(...)` row.
check_sty_rust_109() { need_dir "STY-RUST-109" "src/lib/infrastructure/inbound/rest/handler" && scan_short STY-RUST-109 "src/lib/infrastructure/inbound/rest/handler"; }

# check_sty_rust_110 — a `request_body(...)` declaration names the schema of the body (TechnicalDesign.md § API, STY-RUST-110).
check_sty_rust_110() { need_dir "STY-RUST-110" "src/lib/infrastructure/inbound/rest/handler" && scan_short STY-RUST-110 "src/lib/infrastructure/inbound/rest/handler"; }

# check_sty_rust_111 — every response declared inside a handler's `responses(...)` must name its HTTP `status` (STY-RUST-111).
check_sty_rust_111() { scan_short STY-RUST-111 src; }

# check_sty_rust_112 — every response declared by a `responses(...)` entry in a `#[utoipa::path(...)]` annotation carries `description`, a human-readable description (TechnicalDesign.md § API, STY-RUST-112). sty-rust-112 matches a response entry token tree that declares no top-level `description`; a `description` nested in `headers(...)`/`content(...)` or a `"description"` string inside an `example` does not satisfy it.
check_sty_rust_112() { need_dir "STY-RUST-112" "src/lib/infrastructure/inbound/rest/handler" && scan_short STY-RUST-112 "src/lib/infrastructure/inbound/rest/handler"; }

# check_sty_rust_113 — a response row that declares a payload media type declares the schema of that payload (TechnicalDesign.md § API, STY-RUST-113). sty-rust-113 matches a row inside a `responses(...)` group that carries a `content_type` but no `body`; a row without a media type (a `NO_CONTENT` response) carries no payload and is out of scope.
check_sty_rust_113() { need_dir "STY-RUST-113" "src/lib/infrastructure/inbound/rest/handler" && scan_short STY-RUST-113 "src/lib/infrastructure/inbound/rest/handler"; }

# check_sty_rust_114 — a response in a `#[utoipa::path(...)]` annotation that declares a payload declares the payload media type (TechnicalDesign.md § API, STY-RUST-114). sty-rust-114 matches a response row of `responses(...)` that carries a `body` identifier and no `content_type` identifier; a bodyless row, and a `content(...)` entry that names its media type as the entry key, are not matched.
check_sty_rust_114() { need_dir "STY-RUST-114" "src/lib/infrastructure/inbound/rest/handler" && scan_short STY-RUST-114 "src/lib/infrastructure/inbound/rest/handler"; }

# check_sty_rust_115 — every response header a handler sets at runtime is declared in the endpoint's `#[utoipa::path]` `headers(...)` (TechnicalDesign.md § API, STY-RUST-115). sty-rust-115 extracts each `#[utoipa::path]` attribute and each response-header insert (`...headers_mut().insert(header::CONST, ...)` / `headers.insert(header::CONST, ...)`); pairing the constant with the name a `headers(...)` block declares happens here because an ast-grep rule cannot relate two matches, and because the names are compared case-insensitively (HTTP header names are).
check_sty_rust_115() {
	local id="STY-RUST-115"
	local handler_dir="${1:-src/lib/infrastructure/inbound/rest/handler}"
	local matches file text const name names result=0
	local -A declared_by=()

	need_dir "$id" "$handler_dir" || return 1

	matches="$(scan_json "$id" "$handler_dir")" || return 1
	require_matches "$id" "#[utoipa::path] or response-header insert from $handler_dir" "$matches" || return 1

	# The header names each file declares inside a `headers(...)` block.
	while IFS=$'\t' read -r file names; do
		[ -n "$file" ] || continue
		declared_by["$file"]="$names"
	done < <(printf '%s\n' "$matches" |
		jq -r 'select(.metaVariables.single.CONST | not) | [.file, .text] | @tsv' |
		while IFS=$'\t' read -r file text; do
			names="$(printf '%s' "$text" | awk '
				{ text = text $0 "\n" }
				END {
					n = length(text)
					i = 1
					while (i <= n) {
						p = index(substr(text, i), "headers(")
						if (p == 0) break
						j = i + p - 1 + length("headers(")
						depth = 1
						in_string = 0
						out = ""
						while (j <= n && depth > 0) {
							c = substr(text, j, 1)
							if (in_string) {
								out = out c
								if (c == "\\") { j++; out = out substr(text, j, 1) }
								else if (c == "\"") in_string = 0
								j++
								continue
							}
							if (c == "\"") { in_string = 1; out = out c; j++; continue }
							if (c == "(") { depth++; out = out c; j++; continue }
							if (c == ")") { depth--; if (depth == 0) break; out = out c; j++; continue }
							out = out c
							j++
						}
						printf "%s\n", out
						i = j + 1
					}
				}
			' |
				grep -oE '"[A-Za-z][A-Za-z0-9-]*"[[:space:]]*=' |
				sed -E 's/^"//; s/"[[:space:]]*=.*$//' |
				tr '[:upper:]' '[:lower:]' | sort -u | paste -sd, -)"
			printf '%s\t%s\n' "$file" "$names"
		done)

	# Every non-Content-Type header a handler inserts into a response must be declared.
	while IFS=$'\t' read -r file const; do
		[ -n "$const" ] || continue
		name="$(printf '%s' "$const" | tr '[:upper:]_' '[:lower:]-')"
		[ "$name" = "content-type" ] && continue
		case ",${declared_by[$file]:-}," in
		*",$name,"*) ;;
		*)
			printf 'error: %s: %s: the handler sets the %s response header but the endpoint declares no headers(...) entry for it\n' \
				"$id" "$file" "$const" >&2
			result=1
			;;
		esac
	done < <(printf '%s\n' "$matches" |
		jq -r 'select(.metaVariables.single.CONST) | [.file, .metaVariables.single.CONST.text] | @tsv')

	return "$result"
}

# check_sty_rust_117 — every handler's `responses(...)` declares the success case and every error status the handler can return (TechnicalDesign.md § API, STY-RUST-117). sty-rust-117 extracts each `#[utoipa::path]` attribute, each `impl ... for ApiError` mapping and each `ApiError::Variant` value a handler constructs; the variant-to-status table is read from `api_error.rs`'s exhaustive `status_and_message` match, and the per-file comparison happens here because an ast-grep rule cannot relate two matches or read a second file.
check_sty_rust_117() {
	local id="STY-RUST-117"
	local handler_dir="src/lib/infrastructure/inbound/rest/handler"
	local api_error="src/lib/infrastructure/inbound/rest/api_error.rs"
	local matches file payload kind variant status declared result=0
	local -A variant_status=()
	local -A declared_by=()
	local -A required_by=()

	need_dir "$id" "$handler_dir" || return 1
	need_file "$id" "$api_error" || return 1

	# The ApiError variant -> status table, read from the exhaustive `status_and_message` match rather than restated here.
	while IFS=$'\t' read -r variant status; do
		[ -n "$variant" ] || continue
		variant_status["$variant"]="$status"
	done < <(tr '\n' ' ' <"$api_error" |
		grep -oE 'Self::[A-Za-z][A-Za-z0-9_]*\(?[^)]*\)? *(,|)=> *\(? *StatusCode::[A-Z_]+' |
		sed -E 's/^Self::([A-Za-z0-9_]+).*StatusCode::([A-Z_]+).*/\1\t\2/' | sort -u)

	if [ "${#variant_status[@]}" -eq 0 ]; then
		printf 'error: %s: extracted no ApiError status mapping from %s\n' "$id" "$api_error" >&2
		return 2
	fi

	matches="$(scan_json "$id" "$handler_dir")" || return 1
	require_matches "$id" "#[utoipa::path] attribute from $handler_dir" "$matches" || return 1

	# Classify each match: the annotation's declared statuses, the variants an `impl ... for ApiError` maps, and the variants the body constructs directly.
	while IFS=$'\t' read -r kind file payload; do
		[ -n "$file" ] || continue
		case "$kind" in
		attr)
			while IFS= read -r status; do
				[ -n "$status" ] || continue
				declared_by["$file"]+=" $status"
			done < <(printf '%s' "$payload" |
				sed -E 's/"[^"]*"/#/g' |
				grep -oE 'status[[:space:]]*=[[:space:]]*[A-Z][A-Z0-9_]*' |
				sed -E 's/.*=[[:space:]]*//')
			;;
		impl)
			while IFS= read -r variant; do
				[ -n "$variant" ] || continue
				required_by["$file"]+=" $variant"
			done < <(printf '%s' "$payload" |
				grep -oE 'Self::[A-Z][A-Za-z0-9_]*' | sed 's/^Self:://')
			;;
		direct)
			case "$payload" in
			[A-Z]*) required_by["$file"]+=" $payload" ;;
			esac
			;;
		esac
	done < <(printf '%s\n' "$matches" | jq -r '
		if .metaVariables.single.VARIANT then
			["direct", .file, .metaVariables.single.VARIANT.text] | @tsv
		elif (.text | startswith("#[")) then
			["attr", .file, (.text | gsub("\\s+"; " "))] | @tsv
		else
			["impl", .file, (.text | gsub("\\s+"; " "))] | @tsv
		end')

	for file in "${!declared_by[@]}"; do
		declared=" ${declared_by[$file]} "
		for variant in ${required_by[$file]:-}; do
			status="${variant_status[$variant]:-}"
			if [ -z "$status" ]; then
				printf 'error: %s: %s: ApiError::%s has no status mapping in %s\n' \
					"$id" "$file" "$variant" "$api_error" >&2
				result=1
				continue
			fi
			case "$declared" in
			*" $status "*) ;;
			*)
				printf 'error: %s: %s: the handler returns ApiError::%s (%s) but responses(...) declares no %s row\n' \
					"$id" "$file" "$variant" "$status" "$status" >&2
				result=1
				;;
			esac
		done
		# A redirect endpoint's success is `303 See Other`, so it is the success
		# row STY-RUST-117 requires; every other endpoint answers a 2xx.
		if ! printf '%s\n' "$declared" |
			grep -qE ' (OK|CREATED|ACCEPTED|NO_CONTENT|PARTIAL_CONTENT|SEE_OTHER|20[0-9]) '; then
			printf 'error: %s: %s: responses(...) declares no success (2xx) row\n' \
				"$id" "$file" >&2
			result=1
		fi
	done

	return "$result"
}

# check_sty_rust_118 — a HAL representation keeps its business data at the root of the payload, beside `_links` (TechnicalDesign.md § API, STY-RUST-118; detail § HAL payload guidelines).
check_sty_rust_118() {
	local id="STY-RUST-118"
	local surface="${1:-src/lib/infrastructure/inbound/rest}"
	local file line b64 text key name result=0
	local -a wrapper_keys=()

	need_dir "$id" "$surface" || return 1

	config_list "$id" wrapper_keys wrapper_keys || return 2

	# sty-rust-118 extracts each HAL representation struct; the wrapper-key comparison happens here because an ast-grep rule cannot read rule_enforcer.yaml.
	matches="$(scan_json "$id" "$surface")" || return 1
	if [ -z "$matches" ]; then
		printf 'error: %s: extracted no HAL representation struct from %s\n' "$id" "$surface" >&2
		return 1
	fi

	while IFS=$'\t' read -r file line b64; do
		[ -n "$b64" ] || continue
		text="$(printf '%s' "$b64" | base64 -d)"
		while IFS= read -r name; do
			[ -n "$name" ] || continue
			for key in "${wrapper_keys[@]}"; do
				if [ "$name" = "$key" ]; then
					printf 'error: %s: %s:%s: HAL representation nests its business data under %s; keep business data at the root beside _links\n' \
						"$id" "$file" "$line" "$name" >&2
					result=1
				fi
			done
		done < <(printf '%s\n' "$text" | awk '
			{
				line = $0
				sub(/^[[:space:]]+/, "", line)
				if (line ~ /^#/) {
					if (match(line, /rename[[:space:]]*=[[:space:]]*"[^"]*"/)) {
						r = substr(line, RSTART, RLENGTH)
						sub(/^rename[[:space:]]*=[[:space:]]*"/, "", r)
						sub(/"$/, "", r)
						rename = r
					}
					next
				}
				n = line
				sub(/^pub([[:space:]]*\([^)]*\))?[[:space:]]+/, "", n)
				if (n ~ /^[a-z_][A-Za-z0-9_]*[[:space:]]*:/) {
					name = n
					sub(/[[:space:]]*:.*/, "", name)
					print (rename != "" ? rename : name)
					rename = ""
				}
			}
		')
	done < <(printf '%s\n' "$matches" |
		jq -r '[.file, ((.range.start.line + 1) | tostring), (.text | @base64)] | @tsv')

	return "$result"
}

# check_sty_rust_119 — `_links` is reserved for navigation and related resources (TechnicalDesign.md § API, STY-RUST-119; detail § HAL payload guidelines).
check_sty_rust_119() {
	local id="STY-RUST-119"
	local surface="${1:-src/lib/infrastructure/inbound/rest}"
	local matches rep ty member result=0
	local -A links_type=()
	local -A members=()

	need_dir "$id" "$surface" || return 1

	# sty-rust-119 extracts each `_links` field and every struct field; the type-to-members resolution happens here because an ast-grep rule cannot relate two matches.
	matches="$(scan_json "$id" "$surface")" || return 1
	if [ -z "$matches" ]; then
		printf 'error: %s: extracted no HAL links field from %s\n' "$id" "$surface" >&2
		return 1
	fi

	while IFS=$'\t' read -r rep ty; do
		[ -n "$rep" ] || continue
		links_type["$rep"]="$ty"
	done < <(printf '%s\n' "$matches" |
		jq -r 'select(.metaVariables.single.REP) |
			[.metaVariables.single.REP.text, .metaVariables.single.TYPE.text] | @tsv')

	while IFS=$'\t' read -r rep ty; do
		[ -n "$rep" ] || continue
		members["$rep"]+="${ty}"$'\n'
	done < <(printf '%s\n' "$matches" |
		jq -r 'select(.metaVariables.single.STRUCT) |
			[.metaVariables.single.STRUCT.text, .metaVariables.single.TYPE.text] | @tsv')

	if [ "${#links_type[@]}" -eq 0 ]; then
		printf 'error: %s: extracted no _links field from %s\n' "$id" "$surface" >&2
		return 1
	fi

	for rep in "${!links_type[@]}"; do
		ty="${links_type[$rep]}"
		if [ -z "${members[$ty]+set}" ]; then
			printf 'error: %s: %s._links (%s) is not a HAL links struct; reserve _links for navigation and related resources\n' \
				"$id" "$rep" "$ty" >&2
			result=1
			continue
		fi
		while IFS= read -r member; do
			[ -n "$member" ] || continue
			case "$member" in
			Link | 'Option<Link>') ;;
			*)
				printf 'error: %s: %s._links (%s) carries a %s member; reserve _links for navigation and related resources (a HAL Link)\n' \
					"$id" "$rep" "$ty" "$member" >&2
				result=1
				;;
			esac
		done <<<"${members[$ty]}"
	done

	return "$result"
}

# check_sty_rust_120 — a HAL payload does not use `_embedded` (TechnicalDesign.md § API, STY-RUST-120; detail § HAL payload guidelines).
check_sty_rust_120() {
	local id="STY-RUST-120"
	local surface="${1:-src/lib/infrastructure/inbound/rest}"
	local config matches file line item location result=0
	local -A allowed=()

	need_dir "$id" "$surface" || return 1

	config="$(rule_config "$id")" || return 2
	while IFS= read -r location; do
		[ -n "$location" ] || continue
		allowed["$location"]=1
	done < <(jq -r '.allowed_locations[]?' <<<"$config")

	# sty-rust-120 extracts every `_embedded` use together with its enclosing struct or function; the waiver comparison happens here because an ast-grep rule cannot read rule_enforcer.yaml.
	matches="$(scan_json "$id" "$surface")" || return 1
	[ -n "$matches" ] || return 0

	while IFS=$'\t' read -r file line item; do
		[ -n "$file" ] || continue
		if [ -n "$item" ]; then
			location="${file}::${item}"
		else
			location="$file"
		fi
		if [ -z "${allowed[$location]+set}" ]; then
			printf 'error: %s: %s:%s: HAL payload uses _embedded; keep business data at the root and expose related resources through _links, or record a proven performance need by adding "%s" to allowed_locations\n' \
				"$id" "$file" "$line" "$location" >&2
			result=1
		fi
	done < <(printf '%s\n' "$matches" | jq -r \
		'[.file, ((.range.start.line + 1) | tostring),
			(.metaVariables.single.STRUCT.text // .metaVariables.single.FUNC.text // "")] | @tsv')

	return "$result"
}

# check_sty_rust_121 — the HAL `error` message is a stable, server-authored, client-safe string: it carries no extractor or framework wording and no internal detail — field paths, expected types, parse positions, type names (STY-RUST-121, § Error public payload).
check_sty_rust_121() { need_file "STY-RUST-121" "src/lib/infrastructure/inbound/rest/api_error.rs" && scan_short STY-RUST-121 "src/lib/infrastructure/inbound/rest/api_error.rs"; }

# check_sty_rust_122 — every endpoint handler extracts the query, its own `<Context>Query` when it takes
# parameters or `Query<NoParametersQuery>` when it takes none (STY-RUST-122). The extractor makes the query
# string a closed set: `deny_unknown_fields` answers `400` for an undeclared parameter (REQ-API-022).
check_sty_rust_122() {
	local handler_dir="src/lib/infrastructure/inbound/rest/handler"
	need_dir "STY-RUST-122" "$handler_dir" || return 1
	need_file "STY-RUST-122" "${handler_dir}.rs" || return 1
	scan_short STY-RUST-122 "$handler_dir" "${handler_dir}.rs"
}

# check_sty_rust_123 — the only lint an expectation may name is `clippy::print_stdout`, and only the
# two files whose operator must read a credential the file sinks may not carry may expect it
# (TechnicalDesign.md § 21, STY-RUST-123). sty-rust-123 extracts every expectation attribute — the
# outer `#[expect(...)]`, the inner `#![expect(...)]` and one nested in `cfg_attr(...)` — and the lint
# list and the file exemption are decided here, because an ast-grep rule cannot compare a lint list to
# a literal or read the file path; matching the attribute node, never the code, keeps a `.expect(...)`
# call out of the report.
check_sty_rust_123() {
	local id="STY-RUST-123"
	local app="src/lib/app.rs"
	local seed="src/lib/infrastructure/seed.rs"
	local matches file line text calls args lint result=0
	local -a lints=()

	need_dir "$id" src || return 1

	matches="$(scan_json "$id" src)" || return 1

	while IFS=$'\t' read -r file line text; do
		[ -n "$file" ] || continue
		# The reason may quote code; drop the string literals before reading the lint list.
		text="$(printf '%s' "$text" | sed -E 's/"([^"\\]|\\.)*"//g')"
		calls="$(printf '%s' "$text" | grep -oE 'expect[[:space:]]*\([^)]*\)' || true)"
		[ -n "$calls" ] || continue
		lints=()
		while IFS= read -r args; do
			[ -n "$args" ] || continue
			args="${args#*\(}"
			args="${args%\)}"
			while IFS= read -r lint; do
				lint="${lint//[[:space:]]/}"
				[ -n "$lint" ] || continue
				case "$lint" in
				reason=*) continue ;;
				esac
				lints+=("$lint")
			done < <(printf '%s\n' "$args" | tr ',' '\n')
		done <<<"$calls"
		if [ "${#lints[@]}" -ne 1 ] || [ "${lints[0]}" != "clippy::print_stdout" ]; then
			printf 'error: %s: %s:%s: expectation names %s; only clippy::print_stdout may be expected\n' \
				"$id" "$file" "$line" "${lints[*]:-no lint}" >&2
			result=1
		elif [ "$file" != "$app" ] && [ "$file" != "$seed" ]; then
			printf 'error: %s: %s:%s: clippy::print_stdout may be expected only in %s or %s\n' \
				"$id" "$file" "$line" "$app" "$seed" >&2
			result=1
		fi
	done < <(printf '%s\n' "$matches" |
		jq -r '[.file, ((.range.start.line + 1) | tostring),
			(.text | gsub("\\s+"; " "))] | @tsv')

	return "$result"
}

# check_sty_rust_124 — a Rust comment is one of the allowlisted forms (TechnicalDesign.md § 1,
# STY-RUST-124): the file header `//!`, a `// proves:` line, an AAA marker, a `// TODO` or a
# `// important:` note. sty-rust-124 extracts every comment the allowlist rejects; a plain `//` line
# that continues an `important:` or `TODO` note is allowed here, because the note's first line is the
# one the extraction rule matches and a continuation belongs to it.
check_sty_rust_124() {
	local id="STY-RUST-124"
	local matches file line text allowed result=0

	need_dir "$id" src || return 1

	matches="$(scan_json "$id" src)" || return 1
	[ -n "$matches" ] || return 0

	while IFS=$'\t' read -r file line text; do
		[ -n "$file" ] || continue
		allowed="$(awk -v target="$line" '
			{ line[NR] = $0 }
			END {
				start = target
				while (start > 1 && line[start - 1] ~ /^[[:space:]]*\/\// && line[start - 1] !~ /^[[:space:]]*\/\/(!|\/)/) start--
				allowed = 0
				for (j = start; j <= target; j++) {
					if (line[j] ~ /^[[:space:]]*\/\/[[:space:]]*(important:|TODO(\([^)]*\))?:)/) allowed = 1
					else if (line[j] ~ /^[[:space:]]*\/\/[[:space:]]*(Arrange|Act|Assert)([[:space:]]|$)/) allowed = 0
					else if (line[j] ~ /^[[:space:]]*\/\/[[:space:]]*proves:/) allowed = 0
				}
				print allowed
			}' "$file")"
		if [ "$allowed" != "1" ]; then
			printf 'error: %s: %s:%s: comment is not in the allowlist: %s\n' \
				"$id" "$file" "$line" "$text" >&2
			result=1
		fi
	done < <(printf '%s\n' "$matches" |
		jq -r '[.file, ((.range.start.line + 1) | tostring), (.text | gsub("\\s+"; " "))] | @tsv')

	return "$result"
}

# check_sty_rust_125 — every Rust file opens with a brief `//!` header that names no rule
# (TechnicalDesign.md § 1, STY-RUST-125). A missing header and a header that cites a rule ID are both
# errors.
check_sty_rust_125() { scan_short STY-RUST-125 src; }

# check_arch_001 — the hexagonal dependency direction: dependencies point inward only, `domain` ← `application` ← `infrastructure` (ARCH-001).
check_arch_001() {
	local id="ARCH-001"
	local domain_dir="src/lib/domain"
	local application_dir="src/lib/application"
	local matches file line text result=0

	if [ ! -d "$domain_dir" ] || [ ! -d "$application_dir" ]; then
		printf 'error: %s: missing %s or %s\n' "$id" "$domain_dir" "$application_dir" >&2
		return 1
	fi

	# arch-001 extracts every `use` declaration that reaches toward an outer layer; the scan covers the whole tree, and the file path classifies each match below.
	matches="$(scan_json "$id" src)" || return 1
	[ -n "$matches" ] || return 0

	while IFS=$'\t' read -r file line text; do
		[ -n "$file" ] || continue
		case "$file" in
		"$domain_dir"/*)
			printf 'error: %s: %s:%s: the domain imports %s; dependencies point inward only, so the domain must not reach the application or infrastructure layer\n' \
				"$id" "$file" "$line" "$text" >&2
			result=1
			;;
		"$application_dir"/*)
			if printf '%s' "$text" |
				grep -qE 'crate[[:space:]]*::[[:space:]]*infrastructure'; then
				printf 'error: %s: %s:%s: the application layer imports %s; dependencies point inward only, so it must not reach the infrastructure layer\n' \
					"$id" "$file" "$line" "$text" >&2
				result=1
			fi
			;;
		esac
	done < <(printf '%s\n' "$matches" |
		jq -r '[.file, ((.range.start.line + 1) | tostring),
			(.text | gsub("\\s+"; " "))] | @tsv')

	return "$result"
}

# check_arch_005 — a domain model never invokes a domain service (ARCH-005).
check_arch_005() { need_dir "ARCH-005" "src/lib/domain/model" && scan_short ARCH-005 "src/lib/domain/model"; }

# check_sty_rust_084 — a declaration is private, `pub(crate)` when another module
# names it, and `pub` only at the crate entry points (STY-RUST-084).
check_sty_rust_084() {
	local id="STY-RUST-084"
	local matches index file line vis name key result=0
	local -A files_of=()
	local -A mentions=()
	local -A seen=()

	matches="$(scan_json "$id" src)" || return 1
	require_matches "$id" "item carrying a visibility modifier" "$matches" || return 1

	# "Another module names it" is an identifier occurrence in another file,
	# comments excluded: the approximation STY-RUST-081 already shipped. The index
	# records, per identifier, how many distinct files name it and how often the
	# declaring file does, so a type a wider signature in its own module exposes
	# (the signature lower bound) stays legal while a declaration nothing names
	# does not.
	index="$(mktemp "${TMPDIR:-/tmp}/sty-rust-084.XXXXXX")" || return 1
	while IFS= read -r file; do
		[ -n "$file" ] || continue
		sed -E 's://.*::' "$file" |
			grep -oE '[A-Za-z_][A-Za-z0-9_]*' |
			sed "s|^|${file}"$'\t''|'
	done < <(find src -name '*.rs' | sort) >"$index"
	while IFS=$'\t' read -r file name; do
		[ -n "$name" ] || continue
		key="$name"$'\t'"$file"
		mentions["$key"]=$((${mentions["$key"]:-0} + 1))
		[ -n "${seen[$key]+set}" ] && continue
		seen["$key"]=1
		files_of["$name"]=$((${files_of["$name"]:-0} + 1))
	done <"$index"
	rm -f "$index"

	while IFS=$'\t' read -r file line vis name; do
		[ -n "$name" ] || continue
		case "$vis" in
		*super* | 'pub(in '*)
			printf 'error: %s: %s:%s: %s is %s; a declaration is private, pub(crate) or the crate entry point\n' \
				"$id" "$file" "$line" "$name" "$vis" >&2
			result=1
			continue
			;;
		esac
		if [ "$vis" = "pub" ]; then
			if { [ "$file" = "src/lib/lib.rs" ] && [ "$name" = "app" ]; } ||
				{ [ "$file" = "src/lib/lib.rs" ] && [ "$name" = "openapi_json" ]; } ||
				{ [ "$file" = "src/lib/app.rs" ] && [ "$name" = "run" ]; }; then
				continue
			fi
			printf 'error: %s: %s:%s: %s is pub; only the crate entry points are pub (pub mod app; and pub fn openapi_json in src/lib/lib.rs, pub async fn run in src/lib/app.rs)\n' \
				"$id" "$file" "$line" "$name" >&2
			result=1
			continue
		fi
		key="$name"$'\t'"$file"
		if [ "${files_of[$name]:-0}" -le 1 ] && [ "${mentions[$key]:-0}" -le 1 ]; then
			printf 'error: %s: %s:%s: %s is pub(crate) but no other module names it; make it private\n' \
				"$id" "$file" "$line" "$name" >&2
			result=1
		fi
	done < <(printf '%s\n' "$matches" |
		jq -r '[.file, ((.range.start.line + 1) | tostring),
			.metaVariables.single.VIS.text, .metaVariables.single.NAME.text] | @tsv')

	return "$result"
}

# check_sty_rust_085 — a pair of adjacent imports from one parent module is one
# brace group (STY-RUST-085). The extractor reports each later import of a pair;
# the budget ratchets the count down as the tree merges them, and never up.
check_sty_rust_085() {
	local id="STY-RUST-085"
	local config budget matches count result=0

	config="$(rule_config "$id")" || return 2
	budget="$(jq -r '.max_unmerged_imports // empty' <<<"$config")"
	if [ -z "$budget" ]; then
		printf 'error: %s: rule_enforcer.yaml records no max_unmerged_imports\n' "$id" >&2
		return 1
	fi

	matches="$(scan_json "$id" src)" || return 1
	count="$(printf '%s' "$matches" | jq -s 'length')"

	if [ "$count" -gt "$budget" ]; then
		printf 'error: %s: %s adjacent imports still share a parent module; the recorded budget is %s. Merge the pair into one brace group or lower max_unmerged_imports in rule_enforcer.yaml\n' \
			"$id" "$count" "$budget" >&2
		result=1
	fi

	return "$result"
}

# check_sty_rust_086 — a child module that is not itself a module root is private
# (STY-RUST-086). A leaf declared pub(crate) would let an outside module name the
# child directly again and defeat the compiler check the facade relies on.
check_sty_rust_086() {
	local id="STY-RUST-086"
	local matches result=0
	matches="$(scan_json "$id" src)" || return 1
	while IFS=$'\t' read -r file name; do
		[ -n "$name" ] || continue
		local stem dir child
		stem="$(basename "$file" .rs)"
		dir="$(dirname "$file")"
		if [ "$stem" = "lib" ]; then
			child="$dir/$name"
		else
			child="$dir/$stem/$name"
		fi
		if [ ! -d "$child" ]; then
			printf 'error: %s: %s: %s is a leaf module; declare it private (mod %s;)\n' \
				"$id" "$file" "$name" "$name" >&2
			result=1
		fi
	done < <(printf '%s\n' "$matches" |
		jq -r '[.file, .metaVariables.single.NAME.text] | @tsv')
	return "$result"
}

# check_sty_rust_087 — a test module declares no assertion helper (TechnicalDesign.md § Test
# helpers, STY-RUST-087): assert_eq!/assert!/matches! run inline in the test that owns the
# assertion. Every assert_* function inside a #[cfg(test)] module is a finding; one that itself
# carries a test attribute is a test case, reported as a note instead.
check_sty_rust_087() {
	local id="STY-RUST-087"
	local matches mods items file record start end name line role gate result=0
	local module mod_name i
	local -a records=() mod_starts=() mod_ends=() mod_names=() mod_gates=() starts=() item_lines=()
	local -A role_of=() gate_of=()

	need_dir "$id" src || return 1

	matches="$(scan_json "$id" src)" || return 1
	require_matches "$id" "assertion-named function or inline module from src" "$matches" || return 1

	mods="$(printf '%s\n' "$matches" | jq -r 'select(.metaVariables.single.MOD) |
		[.file, ((.range.start.line + 1) | tostring), ((.range.end.line + 1) | tostring),
		 .metaVariables.single.MOD.text] | @tsv' | sort -t$'\t' -k1,1 -k2,2n)"
	items="$(printf '%s\n' "$matches" | jq -r 'select(.metaVariables.single.FN) |
		[.file, ((.range.start.line + 1) | tostring), .metaVariables.single.FN.text] | @tsv' |
		sort -t$'\t' -k1,1 -k2,2n)"

	while IFS= read -r file; do
		[ -n "$file" ] || continue
		mapfile -t records < <(printf '%s\n' "$mods" | awk -F'\t' -v f="$file" '$1 == f')
		[ "${#records[@]}" -gt 0 ] || continue
		mod_starts=() mod_ends=() mod_names=() mod_gates=() starts=()
		for record in "${records[@]}"; do
			IFS=$'\t' read -r _ start end name <<<"$record"
			mod_starts+=("$start") mod_ends+=("$end") mod_names+=("$name") starts+=("$start")
		done
		item_lines=()
		mapfile -t item_lines < <(printf '%s\n' "$items" | awk -F'\t' -v f="$file" '$1 == f { print $2 }')
		[ "${#item_lines[@]}" -gt 0 ] || continue
		starts+=("${item_lines[@]}")
		role_of=() gate_of=()
		while IFS=$'\t' read -r line role gate; do
			role_of["$file:$line"]="$role" gate_of["$file:$line"]="$gate"
		done < <(decl_roles "$file" "${starts[@]}")
		for ((i = 0; i < ${#mod_starts[@]}; i++)); do
			record="$file:${mod_starts[$i]}"
			mod_gates+=("${gate_of[$record]:-open}")
		done
		while IFS=$'\t' read -r _ line name; do
			[ -n "$name" ] || continue
			module="$(enclosing_module "$line" mod_starts mod_ends mod_names mod_gates)"
			[ -n "$module" ] || continue
			IFS=$'\t' read -r mod_name gate <<<"$module"
			[ "$gate" = "gated" ] || continue
			if [ "${role_of["$file:$line"]:-helper}" = "test" ]; then
				printf 'note: %s: %s:%s: %s carries a test attribute; treat it as a test case\n' \
					"$id" "$file" "$line" "$name" >&2
				continue
			fi
			printf 'error: %s: %s:%s: %s is an assertion helper; assert in the test case instead\n' \
				"$id" "$file" "$line" "$name" >&2
			result=1
		done < <(printf '%s\n' "$items" | awk -F'\t' -v f="$file" '$1 == f')
	done < <(printf '%s\n' "$mods" | cut -f1 | sort -u)

	return "$result"
}

# check_sty_rust_088 — a datastore seed is declared once, in the mod test_helpers of the SQLite
# adapter root (TechnicalDesign.md § Test helpers, STY-RUST-088). A seed_* function in any other
# #[cfg(test)] module is a finding; so is a non-test function of another file whose body runs an
# INSERT INTO statement, which is a seed helper under another name; and so is a seed_* function of
# the root itself when it sits in mod tests instead of the configured helper module. The file, the
# helper module and the name prefix are data in rule_enforcer.yaml.
check_sty_rust_088() {
	local id="STY-RUST-088"
	local matches mods items inserts config file record start end name line func role gate result=0
	local module mod_name seed_module helper_module seed_prefix i
	local -a records=() mod_starts=() mod_ends=() mod_names=() mod_gates=() starts=() item_lines=()
	local -A role_of=() gate_of=() insert_of=()

	config="$(rule_config "$id")" || return 2
	seed_module="$(jq -r '.seed_module // empty' <<<"$config")"
	helper_module="$(jq -r '.helper_module // empty' <<<"$config")"
	seed_prefix="$(jq -r '.seed_prefix // empty' <<<"$config")"
	if [ -z "$seed_module" ] || [ -z "$helper_module" ] || [ -z "$seed_prefix" ]; then
		printf 'error: %s: rule_enforcer.yaml declares no seed_module, helper_module or seed_prefix\n' "$id" >&2
		return 2
	fi

	need_dir "$id" src || return 1
	need_file "$id" "$seed_module" || return 1

	matches="$(scan_json "$id" src)" || return 1
	require_matches "$id" "seed helper, SQL insert or inline module from src" "$matches" || return 1

	mods="$(printf '%s\n' "$matches" | jq -r 'select(.metaVariables.single.MOD) |
		[.file, ((.range.start.line + 1) | tostring), ((.range.end.line + 1) | tostring),
		 .metaVariables.single.MOD.text] | @tsv' | sort -t$'\t' -k1,1 -k2,2n)"
	items="$(printf '%s\n' "$matches" | jq -r 'select(.metaVariables.single.FN) |
		[.file, ((.range.start.line + 1) | tostring), .metaVariables.single.FN.text] | @tsv' |
		sort -t$'\t' -k1,1 -k2,2n)"
	inserts="$(printf '%s\n' "$matches" | jq -r 'select(.metaVariables.single.ENCLOSING) |
		[.file, ((.metaVariables.single.ENCLOSING.range.start.line + 1) | tostring),
		 .metaVariables.single.FUNC.text] | @tsv' | sort -t$'\t' -k1,1 -k2,2n |
		awk -F'\t' '!seen[$0]++')"
	insert_of=()
	while IFS=$'\t' read -r ins_file ins_line _; do
		[ -n "$ins_file" ] || continue
		insert_of["$ins_file:$ins_line"]=1
	done < <(printf '%s\n' "$inserts")

	while IFS= read -r file; do
		[ -n "$file" ] || continue
		mapfile -t records < <(printf '%s\n' "$mods" | awk -F'\t' -v f="$file" '$1 == f')
		[ "${#records[@]}" -gt 0 ] || continue
		mod_starts=() mod_ends=() mod_names=() mod_gates=() starts=()
		for record in "${records[@]}"; do
			IFS=$'\t' read -r _ start end name <<<"$record"
			mod_starts+=("$start") mod_ends+=("$end") mod_names+=("$name") starts+=("$start")
		done
		item_lines=()
		mapfile -t item_lines < <(
			printf '%s\n' "$items" | awk -F'\t' -v f="$file" '$1 == f { print $2 }'
			printf '%s\n' "$inserts" | awk -F'\t' -v f="$file" '$1 == f { print $2 }'
		)
		[ "${#item_lines[@]}" -gt 0 ] || continue
		starts+=("${item_lines[@]}")
		role_of=() gate_of=()
		while IFS=$'\t' read -r line role gate; do
			role_of["$file:$line"]="$role" gate_of["$file:$line"]="$gate"
		done < <(decl_roles "$file" "${starts[@]}")
		for ((i = 0; i < ${#mod_starts[@]}; i++)); do
			record="$file:${mod_starts[$i]}"
			mod_gates+=("${gate_of[$record]:-open}")
		done

		# Clause A and C: a seed_* function outside the configured helper module.
		while IFS=$'\t' read -r _ line name; do
			[ -n "$name" ] || continue
			module="$(enclosing_module "$line" mod_starts mod_ends mod_names mod_gates)"
			[ -n "$module" ] || continue
			IFS=$'\t' read -r mod_name gate <<<"$module"
			[ "$gate" = "gated" ] || continue
			# Only a function that inserts a row, or whose signature names the
			# datastore, is a seed helper; a `seed_*` name alone can be configuration
			# test data (the `seed` configuration section).
			record="$file:$line"
			if [ -z "${insert_of[$record]+set}" ] && ! datastore_fn "$file" "$line"; then
				continue
			fi
			if [ "$file" != "$seed_module" ]; then
				printf 'error: %s: %s:%s: %s is a seed helper declared outside %s; declare it in the %s module there\n' \
					"$id" "$file" "$line" "$name" "$seed_module" "$helper_module" >&2
				result=1
			elif [ "$mod_name" != "$helper_module" ]; then
				printf 'error: %s: %s:%s: %s is declared in mod %s; a seed helper belongs to the %s module\n' \
					"$id" "$file" "$line" "$name" "$mod_name" "$helper_module" >&2
				result=1
			fi
		done < <(printf '%s\n' "$items" | awk -F'\t' -v f="$file" '$1 == f')

		# Clause B: an INSERT INTO in a non-test function of another file is a seed helper
		# under another name. A test case may insert the row it exercises; the root file may.
		[ "$file" = "$seed_module" ] && continue
		while IFS=$'\t' read -r _ line func; do
			[ -n "$func" ] || continue
			case "$func" in
			"$seed_prefix"*) continue ;;
			esac
			module="$(enclosing_module "$line" mod_starts mod_ends mod_names mod_gates)"
			[ -n "$module" ] || continue
			IFS=$'\t' read -r mod_name gate <<<"$module"
			[ "$gate" = "gated" ] || continue
			[ "${role_of["$file:$line"]:-helper}" = "test" ] && continue
			printf 'error: %s: %s:%s: %s runs INSERT INTO in a test module; a datastore seed helper belongs to the %s module of %s\n' \
				"$id" "$file" "$line" "$func" "$helper_module" "$seed_module" >&2
			result=1
		done < <(printf '%s\n' "$inserts" | awk -F'\t' -v f="$file" '$1 == f')
	done < <(printf '%s\n' "$mods" | cut -f1 | sort -u)

	return "$result"
}

# check_sty_rust_089 — a file declares at most one #[cfg(test)] mod tests, and the one module root
# that keeps tests of its own root code keeps only the configured prefix (TechnicalDesign.md
# § Test helpers, STY-RUST-089). Clause A counts the gated mod tests of each file. Clause B holds
# the root named in rule_enforcer.yaml to its root_test_prefix. Whether a test in another root's
# mod tests exercises a descendant is review-only: a test may legitimately name a type from any
# module, so a static "own code" test would be noise.
check_sty_rust_089() {
	local id="STY-RUST-089"
	local matches mods items config file record start end name line role gate result=0
	local module mod_name root_module root_prefix tests_count i
	local -a records=() mod_starts=() mod_ends=() mod_names=() mod_gates=() starts=() item_lines=()
	local -A role_of=() gate_of=()

	config="$(rule_config "$id")" || return 2
	root_module="$(jq -r '.root_test_module // empty' <<<"$config")"
	root_prefix="$(jq -r '.root_test_prefix // empty' <<<"$config")"
	if [ -z "$root_module" ] || [ -z "$root_prefix" ]; then
		printf 'error: %s: rule_enforcer.yaml declares no root_test_module or root_test_prefix\n' "$id" >&2
		return 2
	fi

	need_dir "$id" src || return 1
	need_file "$id" "$root_module" || return 1

	matches="$(scan_json "$id" src)" || return 1
	require_matches "$id" "function or inline module from src" "$matches" || return 1

	mods="$(printf '%s\n' "$matches" | jq -r 'select(.metaVariables.single.MOD) |
		[.file, ((.range.start.line + 1) | tostring), ((.range.end.line + 1) | tostring),
		 .metaVariables.single.MOD.text] | @tsv' | sort -t$'\t' -k1,1 -k2,2n)"
	items="$(printf '%s\n' "$matches" | jq -r 'select(.metaVariables.single.FN) |
		[.file, ((.range.start.line + 1) | tostring), .metaVariables.single.FN.text] | @tsv' |
		sort -t$'\t' -k1,1 -k2,2n)"

	while IFS= read -r file; do
		[ -n "$file" ] || continue
		mapfile -t records < <(printf '%s\n' "$mods" | awk -F'\t' -v f="$file" '$1 == f')
		[ "${#records[@]}" -gt 0 ] || continue
		mod_starts=() mod_ends=() mod_names=() mod_gates=() starts=()
		for record in "${records[@]}"; do
			IFS=$'\t' read -r _ start end name <<<"$record"
			mod_starts+=("$start") mod_ends+=("$end") mod_names+=("$name") starts+=("$start")
		done
		item_lines=()
		mapfile -t item_lines < <(printf '%s\n' "$items" | awk -F'\t' -v f="$file" '$1 == f { print $2 }')
		[ "${#item_lines[@]}" -gt 0 ] && starts+=("${item_lines[@]}")
		role_of=() gate_of=()
		while IFS=$'\t' read -r line role gate; do
			role_of["$file:$line"]="$role" gate_of["$file:$line"]="$gate"
		done < <(decl_roles "$file" "${starts[@]}")
		tests_count=0
		for ((i = 0; i < ${#mod_starts[@]}; i++)); do
			record="$file:${mod_starts[$i]}"
			gate="${gate_of[$record]:-open}"
			mod_gates+=("$gate")
			if [ "${mod_names[$i]}" = "tests" ] && [ "$gate" = "gated" ]; then
				tests_count=$((tests_count + 1))
			fi
		done
		if [ "$tests_count" -gt 1 ]; then
			printf 'error: %s: %s declares %s #[cfg(test)] mod tests; a file declares one\n' \
				"$id" "$file" "$tests_count" >&2
			result=1
		fi
		[ "$file" = "$root_module" ] || continue
		[ "${#item_lines[@]}" -gt 0 ] || continue
		while IFS=$'\t' read -r _ line name; do
			[ -n "$name" ] || continue
			[ "${role_of["$file:$line"]:-helper}" = "test" ] || continue
			module="$(enclosing_module "$line" mod_starts mod_ends mod_names mod_gates)"
			[ -n "$module" ] || continue
			IFS=$'\t' read -r mod_name gate <<<"$module"
			[ "$gate" = "gated" ] && [ "$mod_name" = "tests" ] || continue
			case "$name" in
			"$root_prefix"*) continue ;;
			esac
			printf 'error: %s: %s:%s: %s tests a descendant of the module root; test it in that descendant module (%s* is all that stays)\n' \
				"$id" "$file" "$line" "$name" "$root_prefix" >&2
			result=1
		done < <(printf '%s\n' "$items" | awk -F'\t' -v f="$file" '$1 == f')
	done < <(printf '%s\n' "$mods" | cut -f1 | sort -u)

	return "$result"
}

# check_sty_rust_090 — a test configures its mocks in its own body (TechnicalDesign.md § Test
# helpers, STY-RUST-090). Every `expect_<method>` call of a #[cfg(test)] module is paired with the
# function that encloses it; when that function is not a test case — a helper, a fixture, or an
# impl method of a hand-written double — the expectation is configured outside the test.
check_sty_rust_090() {
	local id="STY-RUST-090"
	local matches mods calls file record start end name line func role gate result=0
	local module mod_name i
	local -a records=() mod_starts=() mod_ends=() mod_names=() mod_gates=() starts=() item_lines=()
	local -A role_of=() gate_of=()

	need_dir "$id" src || return 1

	matches="$(scan_json "$id" src)" || return 1
	require_matches "$id" "mock expectation call or inline module from src" "$matches" || return 1

	mods="$(printf '%s\n' "$matches" | jq -r 'select(.metaVariables.single.MOD) |
		[.file, ((.range.start.line + 1) | tostring), ((.range.end.line + 1) | tostring),
		 .metaVariables.single.MOD.text] | @tsv' | sort -t$'\t' -k1,1 -k2,2n)"
	calls="$(printf '%s\n' "$matches" | jq -r 'select(.metaVariables.single.ENCLOSING) |
		[.file, ((.metaVariables.single.ENCLOSING.range.start.line + 1) | tostring),
		 .metaVariables.single.FUNC.text] | @tsv' | sort -t$'\t' -k1,1 -k2,2n |
		awk -F'\t' '!seen[$0]++')"

	while IFS= read -r file; do
		[ -n "$file" ] || continue
		mapfile -t records < <(printf '%s\n' "$mods" | awk -F'\t' -v f="$file" '$1 == f')
		[ "${#records[@]}" -gt 0 ] || continue
		mod_starts=() mod_ends=() mod_names=() mod_gates=() starts=()
		for record in "${records[@]}"; do
			IFS=$'\t' read -r _ start end name <<<"$record"
			mod_starts+=("$start") mod_ends+=("$end") mod_names+=("$name") starts+=("$start")
		done
		item_lines=()
		mapfile -t item_lines < <(printf '%s\n' "$calls" | awk -F'\t' -v f="$file" '$1 == f { print $2 }')
		[ "${#item_lines[@]}" -gt 0 ] || continue
		starts+=("${item_lines[@]}")
		role_of=() gate_of=()
		while IFS=$'\t' read -r line role gate; do
			role_of["$file:$line"]="$role" gate_of["$file:$line"]="$gate"
		done < <(decl_roles "$file" "${starts[@]}")
		for ((i = 0; i < ${#mod_starts[@]}; i++)); do
			record="$file:${mod_starts[$i]}"
			mod_gates+=("${gate_of[$record]:-open}")
		done
		while IFS=$'\t' read -r _ line func; do
			[ -n "$func" ] || continue
			[ "${role_of["$file:$line"]:-helper}" = "test" ] && continue
			module="$(enclosing_module "$line" mod_starts mod_ends mod_names mod_gates)"
			[ -n "$module" ] || continue
			IFS=$'\t' read -r mod_name gate <<<"$module"
			[ "$gate" = "gated" ] || continue
			printf 'error: %s: %s:%s: %s configures a mock expectation outside a test case; configure it inline in the test body\n' \
				"$id" "$file" "$line" "$func" >&2
			result=1
		done < <(printf '%s\n' "$calls" | awk -F'\t' -v f="$file" '$1 == f')
	done < <(printf '%s\n' "$mods" | cut -f1 | sort -u)

	return "$result"
}

# --- Runner -----------------------------------------------------------------

# SELECTED — the registry entries a `check` invocation selected, in argument order; empty means every registered check (filled by select_rules).
SELECTED=()

# build_batch_filter — the anchored alternation of the rule ids this invocation may request:
# the selected ids when the CLI names rules, otherwise every registered id. Anchor both ends so
# an id never selects a prefix of another.
build_batch_filter() {
	local entry
	local -a ids=()
	if [ "${#SELECTED[@]}" -gt 0 ]; then
		for entry in "${SELECTED[@]}"; do
			ids+=("${entry%%:*}")
		done
	else
		for entry in "${RULES[@]}"; do
			ids+=("${entry%%:*}")
		done
	fi
	local IFS='|'
	BATCH_FILTER="^(${ids[*],,})$"
}

# cleanup_scan_env — remove the per-invocation batch workspace.
cleanup_scan_env() {
	if [ -n "$ENFORCER_TMP" ] && [ -d "$ENFORCER_TMP" ]; then
		rm -rf -- "$ENFORCER_TMP"
	fi
}

# init_scan_env — create the batch workspace and the filter shared by every batched scan.
init_scan_env() {
	ENFORCER_TMP="$(mktemp -d "${TMPDIR:-/tmp}/rule-enforcer.XXXXXX")" ||
		die "cannot create a temporary workspace"
	trap cleanup_scan_env EXIT
	trap 'exit 130' INT
	trap 'exit 143' TERM
	build_batch_filter
}

# validate_rule_files — load every rule once, before any check runs, so a malformed rule/<id>.yml
# is reported once instead of by every check that shares its batch. ast-grep exits 1 for
# error-severity diagnostics and 3 when the filter selects no rule; both mean the files parsed.
validate_rule_files() {
	local probe output status
	probe="$ENFORCER_TMP/probe.rs"
	printf 'fn main() {}\n' >"$probe"
	output="$(ast-grep scan --config "$SGCONFIG" --filter "$BATCH_FILTER" --json=stream "$probe" 2>&1)"
	status=$?
	if [ "$status" -eq 0 ] || [ "$status" -eq 1 ] || [ "$status" -eq 3 ]; then
		return 0
	fi
	printf '%s\n' "$output" >&2
	die_code 2 "malformed ast-grep rule under rule/"
}

# validate_registry — every entry names a known rule and a defined function, and no ID is registered twice.
validate_registry() {
	local entry id fn
	local -A seen=()
	for entry in "${RULES[@]}"; do
		id="${entry%%:*}"
		fn="${entry#*:}"
		if [ -n "${seen[$id]+set}" ]; then
			die "duplicate rule in registry: $id"
		fi
		seen["$id"]=1
		if [ -z "${RULE_TEXT[$id]+set}" ]; then
			die "registry rule $id has no row in $RULEBOOK"
		fi
		if ! declare -F "$fn" >/dev/null; then
			die "registry function is not defined: $fn"
		fi
	done
}

# select_rules — resolve the rule IDs named on the command line into SELECTED, keeping argument order and ignoring a repeated ID; an unknown ID or a rulebook rule with no registered check is a usage error.
select_rules() {
	local id entry
	local -A registered=()
	local -A seen=()

	for entry in "${RULES[@]}"; do
		registered["${entry%%:*}"]="$entry"
	done
	for id in "$@"; do
		if [ -z "${RULE_TEXT[$id]+set}" ]; then
			die_code 64 "unknown rule id: $id (run script/rule_enforcer.sh list for the registered rules)"
		fi
		if [ -z "${registered[$id]+set}" ]; then
			die_code 64 "rule $id has no registered check (run script/rule_enforcer.sh uncovered)"
		fi
		if [ -n "${seen[$id]+set}" ]; then
			continue
		fi
		seen["$id"]=1
		SELECTED+=("${registered[$id]}")
	done
}

# run_checks — run every registered check, or every selected one, in receipt order through a bounded
# pool, then replay the results in registry order: each failure as `FAIL <ID> (<Section>) — <Rule>`
# with the check's output indented below, then a tally.
run_checks() {
	local entry id fn rc failed=0 total=0 max running=0 outdir
	local -a entries=("${RULES[@]}")

	if [ "${#SELECTED[@]}" -gt 0 ]; then
		entries=("${SELECTED[@]}")
	fi

	max="${RULE_ENFORCER_JOBS:-}"
	if ! [[ $max =~ ^[1-9][0-9]*$ ]]; then
		max="$(nproc 2>/dev/null || printf '4')"
	fi
	[ "$max" -gt 8 ] && max=8

	outdir="$ENFORCER_TMP/out"
	mkdir -p "$outdir"

	for entry in "${entries[@]}"; do
		id="${entry%%:*}"
		fn="${entry#*:}"
		total=$((total + 1))

		while [ "$running" -ge "$max" ]; do
			wait -n || true
			running=$((running - 1))
		done
		(
			"$fn" >"$outdir/$id" 2>&1
			printf '%s\n' "$?" >"$outdir/$id.rc"
		) &
		running=$((running + 1))
	done
	wait

	for entry in "${entries[@]}"; do
		id="${entry%%:*}"
		rc="$(<"$outdir/$id.rc")"
		rc="${rc:-1}"

		if [ "$rc" -eq 0 ] && [ "$VERBOSE" -eq 1 ]; then
			printf 'ok   %s (%s)\n' "$id" "${RULE_SECTION[$id]}"
		fi

		if [ "$rc" -ne 0 ]; then
			failed=$((failed + 1))
			printf 'FAIL %s (%s) — %s\n' "$id" "${RULE_SECTION[$id]}" "${RULE_TEXT[$id]}"
			if [ -s "$outdir/$id" ]; then
				sed 's/^/    /' "$outdir/$id"
			fi
		fi
	done

	if [ "${#SELECTED[@]}" -gt 0 ]; then
		printf '%s rulebook rule(s), %s registered, %s selected, %s failed\n' \
			"${#RULE_TEXT[@]}" "${#RULES[@]}" "$total" "$failed"
	else
		printf '%s rulebook rule(s), %s registered, %s failed\n' \
			"${#RULE_TEXT[@]}" "$total" "$failed"
	fi
	[ "$failed" -eq 0 ]
}

cmd_uncovered() {
	local entry id
	local -A registered=()
	for entry in "${RULES[@]}"; do
		registered["${entry%%:*}"]=1
	done

	while IFS= read -r id; do
		[ -n "$id" ] || continue
		if [ -z "${registered[$id]+set}" ]; then
			print_rule "$id"
		fi
	done < <(printf '%s\n' "${!RULE_TEXT[@]}" | sort)
	return 0
}

cmd_list() {
	local entry
	for entry in "${RULES[@]}"; do
		print_rule "${entry%%:*}"
	done
	return 0
}

main() {
	local cmd="check" arg
	local -a ids=()
	while [ "$#" -gt 0 ]; do
		arg="$1"
		shift
		case "$arg" in
		-v | --verbose)
			VERBOSE=1
			;;
		check | uncovered | list)
			cmd="$arg"
			;;
		help | -h | --help)
			cmd="help"
			;;
		*)
			if [[ $arg =~ ^[A-Z][A-Z0-9]*(-[A-Z0-9]+)*-[0-9]+$ ]]; then
				ids+=("$arg")
			else
				usage >&2
				return 64
			fi
			;;
		esac
	done

	if [ "${#ids[@]}" -gt 0 ] && [ "$cmd" != "check" ]; then
		usage >&2
		return 64
	fi

	case "$cmd" in
	check)
		cd -- "$REPO_ROOT" || die "cannot enter $REPO_ROOT"
		read_rulebook
		validate_config
		warn_unknown_config_rules
		validate_registry
		if [ "${#ids[@]}" -gt 0 ]; then
			select_rules "${ids[@]}"
		fi
		init_scan_env
		validate_rule_files
		run_checks
		;;
	uncovered)
		cd -- "$REPO_ROOT" || die "cannot enter $REPO_ROOT"
		read_rulebook
		cmd_uncovered
		;;
	list)
		cd -- "$REPO_ROOT" || die "cannot enter $REPO_ROOT"
		read_rulebook
		cmd_list
		;;
	help)
		usage
		return 0
		;;
	esac
}

main "$@"
