EMCC ?= $(shell command -v emcc || echo $(HOME)/.local/share/emsdk/upstream/emscripten/emcc)
SOURCES = pkg.elc $(filter-out %/main.elc, $(wildcard ../theory-*/*.elc))
EMFLAGS = -O2 --no-entry -sENVIRONMENT=web -sSINGLE_FILE=1 -sWASM_ASYNC_COMPILATION=0 \
	-sEXPORTED_FUNCTIONS=_parse,_free -sEXPORTED_RUNTIME_METHODS=ccall,UTF8ToString

.PHONY: all clean

all: ../impl-web/pkg.js

pkg.c: $(SOURCES)
	elcc pkg.elc pkg.c

../impl-web/pkg.js: pkg.c
	$(EMCC) $(EMFLAGS) pkg.c -o ../impl-web/pkg.js

clean:
	rm -f pkg.c ../impl-web/pkg.js
