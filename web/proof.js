// 증명 문서(proof.html)의 모델과 전수 검사
// 위쪽은 문서의 정의를 그대로 옮긴 모델이고, 아래쪽은 그 모델과 실제 변환기(pkg.js)를 모든 경우에 대해 견주는 검사입니다

const chr = String.fromCodePoint;
const code = (c) => c.codePointAt(0);

const SYLLABLE = code("가");
const INITIAL = code("ᄀ");
const MEDIAL = code("ᅡ");
const FINAL = code("ᆨ");
const NONE = ""; // 받침 없음

// 옛 자모까지 포함한 범위 (src/jamo/jamo_kind.elc)
const OLD_INITIAL_LAST = code("ᅞ");
const OLD_MEDIAL_LAST = code("ᆧ");
const OLD_FINAL_LAST = code("ᇿ");

// ---- 정의 1: 음절 번호 ----

const phi = (i, m, f) => 28 * (21 * i + m) + f;
const psi = (n) => [Math.floor(n / 588), Math.floor(n / 28) % 21, n % 28];

// ---- 정의 2: 치환 (rules/rules_translate.elc) ----

const RULES = new Map([
    ["ᅀ", "ᄋ"],
    ["ᄫ", "ᄋ"],
    ["ᅌ", "ᄋ"],
    ["ᅙ", "ᄋ"],
    ["ᅇ", "ᄋ"],
    ["ᄡ", "ᄊ"],
    ["ᄲ", "ᄈ"],
    ["ᄭ", "ᄁ"],
    ["ᄯ", "ᄄ"],
    ["ᄶ", "ᄍ"],

    ["ᆞ", "ᅡ"],
    ["ᆢ", "ᅣ"],
    ["ᆡ", "ᅢ"],

    ["ᇫ", "ᆺ"],
    ["ᇰ", "ᆼ"],
    ["ᇙ", "ᆯ"],
]);
const DROPS = new Set(["ᇹ"]);

const translate = (c) => RULES.get(c) ?? c;
const translateFinal = (c) => (DROPS.has(c) ? NONE : translate(c));

// ---- 정의 3: 연음 (rules/rules_link.elc) ----

const ONSETS = new Map([
    ["ᆨ", "ᄀ"],
    ["ᆩ", "ᄁ"],
    ["ᆫ", "ᄂ"],
    ["ᆮ", "ᄃ"],
    ["ᆯ", "ᄅ"],
    ["ᆷ", "ᄆ"],
    ["ᆸ", "ᄇ"],
    ["ᆺ", "ᄉ"],
    ["ᆻ", "ᄊ"],
    ["ᆽ", "ᄌ"],
    ["ᆾ", "ᄎ"],
    ["ᆿ", "ᄏ"],
    ["ᇀ", "ᄐ"],
    ["ᇁ", "ᄑ"],
    ["ᇂ", "ᄒ"],

    ["ᆪ", "ᄉ"],
    ["ᆬ", "ᄌ"],
    ["ᆭ", "ᄒ"],
    ["ᆰ", "ᄀ"],
    ["ᆱ", "ᄆ"],
    ["ᆲ", "ᄇ"],
    ["ᆳ", "ᄉ"],
    ["ᆴ", "ᄐ"],
    ["ᆵ", "ᄑ"],
    ["ᆶ", "ᄒ"],
    ["ᆹ", "ᄉ"],
]);
const REMAINS = new Map([
    ["ᆪ", "ᆨ"],
    ["ᆬ", "ᆫ"],
    ["ᆭ", "ᆫ"],
    ["ᆰ", "ᆯ"],
    ["ᆱ", "ᆯ"],
    ["ᆲ", "ᆯ"],
    ["ᆳ", "ᆯ"],
    ["ᆴ", "ᆯ"],
    ["ᆵ", "ᆯ"],
    ["ᆶ", "ᆯ"],
    ["ᆹ", "ᆸ"],
]);

// 자모 [초성, 중성, 종성] 둘 -> 연음을 거친 뒤의 둘
function link(prev, next) {
    const onset = ONSETS.get(prev[2]);

    if (next[0] !== "ᄋ" || onset === undefined) return [prev, next];

    return [
        [prev[0], prev[1], REMAINS.get(prev[2]) ?? NONE],
        [onset, next[1], next[2]],
    ];
}

// ---- 자모와 음절 사이 ----

// 현대 자모가 아니면 -1
function index(c, first, count) {
    const k = code(c) - first;

    return k >= 0 && k < count ? k : -1;
}

const finalAt = (f) => (f === 0 ? NONE : chr(FINAL + f - 1));

// 현대 음절로 합칠 수 없으면 null
function fuse([initial, medial, final]) {
    const i = index(initial, INITIAL, 19);
    const m = index(medial, MEDIAL, 21);
    const f = final === NONE ? 0 : index(final, FINAL, 27) + 1;

    if (i < 0 || m < 0 || (final !== NONE && f === 0)) return null;

    return chr(SYLLABLE + phi(i, m, f));
}

function split(syllable) {
    const [i, m, f] = psi(code(syllable) - SYLLABLE);

    return [chr(INITIAL + i), chr(MEDIAL + m), finalAt(f)];
}

// 치환한 뒤 합친 음절, 합칠 수 없으면 null
const modern = ([initial, medial, final]) => fuse([translate(initial), translate(medial), translateFinal(final)]);

// ---- 실제 변환기 ----

// 변환기는 부를 때마다 메모리를 조금씩 돌려주지 않아서 수십만 번 부르면 메모리가 바닥납니다
// 그래서 읽힌 글자 수를 세어 두었다가, 검사 사이사이에 변환기를 새로 띄웁니다
const RELOAD_AFTER = 100000;
let spent = 0;

// 변환기가 읽어 낸 발음, 오류면 null
function speech(text) {
    spent += text.length;

    const ptr = Module.ccall("parse", "number", ["string"], [text]);
    const result = JSON.parse(Module.UTF8ToString(ptr));

    Module._free(ptr);

    return result.error ? null : result.map((sound) => sound.speek).join("");
}

// ---- 전수 검사 ----
// cases() 는 경우 하나마다 통과면 null, 아니면 반례를 설명하는 글을 냅니다

const range = (first, last) => Array.from({ length: last - first + 1 }, (_, k) => chr(first + k));
const show = (value) => (value === null ? "오류" : `'${value}'`);

const MODERN_INITIALS = range(INITIAL, INITIAL + 18);
const MODERN_MEDIALS = range(MEDIAL, MEDIAL + 20);
const MODERN_FINALS = [NONE, ...range(FINAL, FINAL + 26)];

const OLD_INITIALS = range(INITIAL, OLD_INITIAL_LAST);
const OLD_MEDIALS = range(MEDIAL, OLD_MEDIAL_LAST);
const OLD_FINALS = [NONE, ...range(FINAL, OLD_FINAL_LAST)];

const ruled = (letters) => letters.filter((c) => RULES.has(c) || DROPS.has(c));

// 정리 3 이 말하는 "변환되는 자모"
const SUPPORTED_INITIALS = [...MODERN_INITIALS, ...ruled(OLD_INITIALS)];
const SUPPORTED_MEDIALS = [...MODERN_MEDIALS, ...ruled(OLD_MEDIALS)];
const SUPPORTED_FINALS = [...MODERN_FINALS, ...ruled(OLD_FINALS)];

const SYLLABLES = range(SYLLABLE, SYLLABLE + 11171);

const CHECKS = [
    {
        id: "formula",
        total: 2 * 11172,
        *cases() {
            for (let i = 0; i < 19; i++)
                for (let m = 0; m < 21; m++)
                    for (let f = 0; f < 28; f++) {
                        const n = phi(i, m, f);
                        const [a, b, c] = psi(n);
                        const ok = n >= 0 && n <= 11171 && a === i && b === m && c === f;

                        yield ok ? null : `ψ(φ(${i}, ${m}, ${f})) = (${a}, ${b}, ${c})`;
                    }

            for (let n = 0; n <= 11171; n++) {
                const [i, m, f] = psi(n);
                const ok = i >= 0 && i < 19 && m >= 0 && m < 21 && f >= 0 && f < 28 && phi(i, m, f) === n;

                yield ok ? null : `φ(ψ(${n})) = ${phi(i, m, f)}`;
            }
        },
    },
    {
        id: "program",
        total: 2 * 11172,
        *cases() {
            // 자모를 늘어놓은 입력 -> 합성이 φ 와 같은가
            for (let i = 0; i < 19; i++)
                for (let m = 0; m < 21; m++)
                    for (let f = 0; f < 28; f++) {
                        const input = chr(INITIAL + i) + chr(MEDIAL + m) + finalAt(f);
                        const want = chr(SYLLABLE + phi(i, m, f));
                        const got = speech(input);

                        yield got === want ? null : `자모 (${i}, ${m}, ${f}) 을 ${show(got)} 로 합쳤다 (기대 ${show(want)})`;
                    }

            // 완성된 음절 -> 분해했다 합치면 그대로인가
            for (const syllable of SYLLABLES) {
                const got = speech(syllable);

                yield got === syllable ? null : `'${syllable}' 을 분해했다 합치니 ${show(got)} 가 되었다`;
            }
        },
    },
    {
        id: "idempotent",
        total: SUPPORTED_INITIALS.length * SUPPORTED_MEDIALS.length * SUPPORTED_FINALS.length,
        *cases() {
            for (const initial of SUPPORTED_INITIALS)
                for (const medial of SUPPORTED_MEDIALS)
                    for (const final of SUPPORTED_FINALS) {
                        const input = initial + medial + final;
                        const once = speech(input);
                        const twice = once === null ? null : speech(once);

                        yield once !== null && once === twice ? null : `'${input}' 한 번 ${show(once)}, 두 번 ${show(twice)}`;
                    }
        },
    },
    {
        id: "success",
        total: OLD_INITIALS.length * OLD_MEDIALS.length * OLD_FINALS.length,
        *cases() {
            for (const initial of OLD_INITIALS)
                for (const medial of OLD_MEDIALS)
                    for (const final of OLD_FINALS) {
                        const input = initial + medial + final;
                        const want = modern([initial, medial, final]);
                        const got = speech(input);

                        yield got === want ? null : `'${input}' 변환기 ${show(got)}, 정리 ${show(want)}`;
                    }
        },
    },
    {
        id: "link",
        total: 11172 * 19 + 28 * 11172,
        *cases() {
            const BATCH = 256;

            // 띄어쓰기는 연음을 끊으므로, 쌍을 띄어 써서 한 번에 여러 쌍을 읽힙니다
            function* batch(pairs) {
                const got = speech(pairs.map(([a, b]) => a + b).join(" ")).split(" ");

                for (let k = 0; k < pairs.length; k++) {
                    const [a, b] = pairs[k];
                    const [prev, next] = link(split(a), split(b));
                    const want = [fuse(prev), fuse(next)];
                    const ok = want[0] !== null && want[1] !== null && got[k] === want[0] + want[1];

                    yield ok ? null : `'${a}${b}' 변환기 '${got[k]}', 정리 ${show(want[0])} ${show(want[1])}`;
                }
            }

            function* all(pairs) {
                let pending = [];

                for (const pair of pairs) {
                    pending.push(pair);

                    if (pending.length === BATCH) {
                        yield* batch(pending);
                        pending = [];
                    }
                }

                if (pending.length > 0) yield* batch(pending);
            }

            // 모든 앞 음절 x 모든 초성으로 시작하는 뒤 음절
            yield* all(
                (function* () {
                    for (const a of SYLLABLES) for (const i of MODERN_INITIALS) yield [a, fuse([i, "ᅡ", NONE])];
                })(),
            );

            // 모든 받침 x 모든 뒤 음절
            yield* all(
                (function* () {
                    for (const f of MODERN_FINALS) for (const b of SYLLABLES) yield [fuse(["ᄀ", "ᅡ", f]), b];
                })(),
            );
        },
    },
];

// ---- 문서에 그리기 ----

if (typeof document !== "undefined") {
    const count = (n) => n.toLocaleString("ko-KR");
    const cell = (c) => (c === NONE ? `<td class="none">없음</td>` : `<td>${c}</td>`);
    const rows = (pairs) => pairs.map((row) => `<tr>${row.map(cell).join("")}</tr>`).join("");

    const TABLES = {
        rules: [...RULES, ...[...DROPS].map((c) => [c, NONE])],
        singles: [...ONSETS].filter(([f]) => !REMAINS.has(f)),
        doubles: [...REMAINS].map(([f, remain]) => [f, remain, ONSETS.get(f)]),
    };

    for (const body of document.querySelectorAll("tbody[data-table]")) {
        body.innerHTML = rows(TABLES[body.dataset.table]);
    }

    const pause = () => new Promise((resolve) => setTimeout(resolve));

    // pkg.js 를 다시 읽혀서 새 변환기를 띄웁니다
    function reload() {
        return new Promise((resolve, reject) => {
            const script = document.createElement("script");

            Module = undefined;
            spent = 0;
            script.src = "pkg.js";
            script.onload = () => (script.remove(), resolve());
            script.onerror = () => reject(new Error("pkg.js 를 다시 불러오지 못했다"));
            document.head.append(script);
        });
    }

    async function run(check) {
        const mark = document.querySelector(`[data-check="${check.id}"]`);
        let done = 0;
        let last = performance.now();

        try {
            for (const failure of check.cases()) {
                if (failure !== null) {
                    mark.className = "check fail";
                    mark.textContent = `반례 발견: ${failure}`;

                    return;
                }

                done++;

                if (spent > RELOAD_AFTER) await reload();

                if (done % 256 === 0 && performance.now() - last > 30) {
                    mark.textContent = `검사 중 ${count(done)} / ${count(check.total)}`;
                    await pause();
                    last = performance.now();
                }
            }
        } catch (e) {
            mark.className = "check fail";
            mark.textContent = `검사를 실행하지 못했다: ${e.message ?? e}`;

            return;
        }

        if (done !== check.total) {
            mark.className = "check fail";
            mark.textContent = `경우의 수가 맞지 않는다: ${count(done)} / ${count(check.total)}`;

            return;
        }

        mark.className = "check pass";
        mark.textContent = `${count(done)}가지 경우 모두 통과`;
    }

    (async () => {
        for (const check of CHECKS) await run(check);
    })();
}
