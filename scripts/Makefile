# SPRT helper for Shiny Engine. Works from any folder inside the repo (e.g. scripts/).
#
#   make base               build the baseline from a git ref (default: HEAD) into $(SPRT_DIR)/shiny_base
#   make base BASE=abc123   build the baseline from a specific commit, branch or tag
#   make new                build the working tree (uncommitted changes included) into $(SPRT_DIR)/shiny_new
#   make new NEW=abc123     build a commit, branch or tag into $(SPRT_DIR)/shiny_new instead
#   make sprt NEW=abc123    run SPRT with that commit as new (working tree untouched)
#   make sprt               build new, then run SPRT new vs base
#   make sprt ELO1=10       same, with bounds [0, 10]
#   make sanity             base vs base: should not pass (checks the setup and time losses)
#   make sprt NEW_OPTS="option.Threads=2"   per-engine UCI options (also BASE_OPTS), e.g. to test threads
#
# Any variable below can be overridden on the command line, e.g. make sprt TC=10+0.1 CONCURRENCY=3

SPRT_DIR    ?= $(HOME)/Desktop/sprt
FASTCHESS   ?= $(HOME)/Desktop/fastchess/fastchess
BOOK        ?= $(SPRT_DIR)/UHO_Lichess_4852_v1.epd
BASE        ?= HEAD
NEW         ?=
NEW_OPTS    ?=
BASE_OPTS   ?=

TC          ?= 8+0.08
ROUNDS      ?= 20000
ELO0        ?= 0
ELO1        ?= 5
ALPHA       ?= 0.05
BETA        ?= 0.05

# physical cores minus one (macOS, then Linux), at least 1
CORES       := $(shell sysctl -n hw.physicalcpu 2>/dev/null || nproc 2>/dev/null || echo 2)
CONCURRENCY ?= $(shell c=$$(( $(CORES) - 1 )); [ $$c -lt 1 ] && c=1; echo $$c)

REPO        := $(shell git rev-parse --show-toplevel)
BASE_BIN    := $(SPRT_DIR)/shiny_base
NEW_BIN     := $(SPRT_DIR)/shiny_new
BASE_SRC    := $(SPRT_DIR)/base-src
NEW_SRC     := $(SPRT_DIR)/new-src

FASTCHESS_ARGS = \
	-each tc=$(TC) \
	-openings file=$(BOOK) format=epd order=random \
	-rounds $(ROUNDS) -repeat -concurrency $(CONCURRENCY) -recover \
	-sprt elo0=$(ELO0) elo1=$(ELO1) alpha=$(ALPHA) beta=$(BETA) \
	-pgnout file=$(SPRT_DIR)/games.pgn \
	-config outname=$(SPRT_DIR)/config.json

.PHONY: base new sprt sanity

# Exports the committed code at $(BASE) into a separate folder and builds it there,
# so your working tree is never touched. Uncommitted changes are NOT in the baseline.
# The binary name is read from that commit's Cargo.toml, so older commits (chess_engine) work too.
base:
	@mkdir -p $(SPRT_DIR)
	rm -rf $(BASE_SRC) && mkdir -p $(BASE_SRC)
	git -C $(REPO) archive $(BASE) | tar -x -C $(BASE_SRC)
	cd $(BASE_SRC) && CARGO_TARGET_DIR=$(SPRT_DIR)/base-target cargo build --release
	bin=$$(sed -n 's/^name *= *"\(.*\)"/\1/p' $(BASE_SRC)/Cargo.toml | head -1) && \
		rm -f $(BASE_BIN) && cp $(SPRT_DIR)/base-target/release/$$bin $(BASE_BIN)
	@git -C $(REPO) rev-parse --short $(BASE) > $(SPRT_DIR)/base.commit
	@echo "baseline = $$(cat $(SPRT_DIR)/base.commit)"

# Builds the current working tree, including uncommitted changes.
# With NEW=<commit>, builds that commit instead, like 'base' does.
new:
	@mkdir -p $(SPRT_DIR)
ifeq ($(NEW),)
	cd $(REPO) && cargo build --release
	bin=$$(sed -n 's/^name *= *"\(.*\)"/\1/p' $(REPO)/Cargo.toml | head -1) && \
		rm -f $(NEW_BIN) && cp $(REPO)/target/release/$$bin $(NEW_BIN)
	@echo "working tree" > $(SPRT_DIR)/new.commit
else
	rm -rf $(NEW_SRC) && mkdir -p $(NEW_SRC)
	git -C $(REPO) archive $(NEW) | tar -x -C $(NEW_SRC)
	cd $(NEW_SRC) && CARGO_TARGET_DIR=$(SPRT_DIR)/new-target cargo build --release
	bin=$$(sed -n 's/^name *= *"\(.*\)"/\1/p' $(NEW_SRC)/Cargo.toml | head -1) && \
		rm -f $(NEW_BIN) && cp $(SPRT_DIR)/new-target/release/$$bin $(NEW_BIN)
	@git -C $(REPO) rev-parse --short $(NEW) > $(SPRT_DIR)/new.commit
endif

sprt: new
	@test -x $(BASE_BIN) || { echo "no baseline: run 'make base' first"; exit 1; }
	@test -f $(BOOK) || { echo "opening book not found: $(BOOK)"; exit 1; }
	@echo "new $$(cat $(SPRT_DIR)/new.commit) [$(NEW_OPTS)] vs base $$(cat $(SPRT_DIR)/base.commit 2>/dev/null) [$(BASE_OPTS)], bounds [$(ELO0), $(ELO1)], concurrency $(CONCURRENCY)"
	$(FASTCHESS) \
		-engine cmd=$(NEW_BIN) name=new $(NEW_OPTS) \
		-engine cmd=$(BASE_BIN) name=base $(BASE_OPTS) \
		$(FASTCHESS_ARGS)

sanity:
	@test -x $(BASE_BIN) || { echo "no baseline: run 'make base' first"; exit 1; }
	@test -f $(BOOK) || { echo "opening book not found: $(BOOK)"; exit 1; }
	$(FASTCHESS) \
		-engine cmd=$(BASE_BIN) name=base_a \
		-engine cmd=$(BASE_BIN) name=base_b \
		$(FASTCHESS_ARGS)
