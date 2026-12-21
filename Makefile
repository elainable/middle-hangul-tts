ELCC ?= elcc
CC ?= cc
OCAMLOPT ?= ocamlopt
EMCC ?= $(shell command -v emcc || echo $(HOME)/.local/share/emsdk/upstream/emscripten/emcc)
STAGES = jamo parser translate speak
SOURCES = $(wildcard src/*/*.elc rules/*.elc)
EMFLAGS = -O2 --no-entry -sENVIRONMENT=web -sSINGLE_FILE=1 -sWASM_ASYNC_COMPILATION=0 \
	-sEXPORTED_FUNCTIONS=_parse,_free -sEXPORTED_RUNTIME_METHODS=ccall,UTF8ToString

.PHONY: all demo web proof clean

all: demo

# each stage's main.elc shows what that stage does to a few lines of old text
demo: $(STAGES:%=build/%)
	@for stage in $(STAGES); do echo "== $$stage"; build/$$stage; done

build/%: $(SOURCES)
	@mkdir -p build
	$(ELCC) src/$*/main.elc build/$*.c
	$(CC) -o $@ build/$*.c

web: web/pkg.js

web/pkg.js: web/pkg.elc $(SOURCES)
	@mkdir -p build
	$(ELCC) web/pkg.elc build/pkg.c
	$(EMCC) $(EMFLAGS) build/pkg.c -o $@

proof: build/proof build/proof_speak
	build/proof build/proof_speak

build/proof_speak: proof/speak.elc $(SOURCES)
	@mkdir -p build
	$(ELCC) proof/speak.elc build/proof_speak.c
	$(CC) -o $@ build/proof_speak.c

build/proof: proof/proof.ml
	@mkdir -p build
	$(OCAMLOPT) -c proof/proof.ml -o build/proof.cmx
	$(OCAMLOPT) -o $@ build/proof.cmx

clean:
	rm -rf build web/pkg.js
