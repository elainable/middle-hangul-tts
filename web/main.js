function parse(text) {
    const ptr = Module.ccall("parse", "number", ["string"], [text]);
    const result = JSON.parse(Module.UTF8ToString(ptr));
    Module._free(ptr);
    if (result.error) throw new Error(result.error);
    return result;
}
const $ = (id) => document.getElementById(id);
const [input, output, error, view, caption] = ["input", "output", "error", "view", "caption"].map($);

const LEAD = 0.12; // TTS 앞쪽 무음 (초)
const TAIL = 0.2; // TTS 뒤쪽 무음 (초)
const CHUNK = 80;
const SMOOTH = 0.35;
const PREFETCH_DELAY = 500;
const SPACE = 0.7; // 띄어쓰기 쉼 길이 (글자 1개 대비)
const MAX_GAP = 0.3;

// 띄어쓰기는 parse 결과에서 발음이 " " 인 칸으로 따로 들어옵니다
const isSpace = (c) => c.speek === " ";
const isPause = (c) => c.speek === ",";

let chars = [];
let chunks = [];
let cache = new Map();
let session = 0;
let audio = null;
let lit = -1;
let litChunk = null;
let prefetchTimer = 0;

function render() {
    try {
        chars = parse(input.value);
        error.textContent = "";
    } catch (e) {
        chars = [];
        error.textContent = e.message ?? String(e);
    }
    output.innerHTML = chars
        .map((c) => `<tr class="${c.tone}${isSpace(c) ? " space" : ""}"><td>${c.spell}</td><td>${c.speek}</td><td>${c.tone}</td><td>${c.pitch.toFixed(2)}</td><td>${c.rate.toFixed(2)}</td></tr>`)
        .join("");
    view.innerHTML = chars.map((c) => `<span class="${c.tone}${isSpace(c) ? " gap" : isPause(c) ? " stop" : " syl"}">${c.spell}</span>`).join("");
    chunks = [];
    let from = 0;
    for (let i = 0; i < chars.length; i++) {
        const c = chars[i];
        if (isPause(c) || (isSpace(c) && i - from >= CHUNK)) addChunk(from, i), (from = i + 1);
    }
    addChunk(from, chars.length);
}

function addChunk(start, end) {
    while (start < end && isSpace(chars[start])) start++;
    while (end > start && isSpace(chars[end - 1])) end--;
    if (start === end) return;
    const items = chars.slice(start, end);
    const offsets = [];
    let total = 0;
    for (const c of items) offsets.push(total), (total += isSpace(c) ? SPACE : 1);
    const text = items.map((c) => c.speek).join("");
    chunks.push({ start, items, offsets, total, text });
}

function highlight(index = -1) {
    if (index === lit) return;
    output.rows[lit]?.classList.remove("playing");
    view.children[lit]?.classList.remove("playing");
    const mark = view.children[index];
    output.rows[index]?.classList.add("playing");
    mark?.classList.add("playing");
    mark?.scrollIntoView({ block: "nearest", inline: "nearest" });
    lit = index;
    read(chunks.find((c) => index >= c.start && index < c.start + c.items.length) ?? null);
}

// 방점은 글자 앞에 거성 · 상성 : 으로 적습니다
const TONE_MARK = { HIGH: "·", LONG: ":", LOW: "" };

// 읽고 있는 구절만 밝히고, 그 구절의 표기와 발음을 아래 자막에 띄웁니다
function read(chunk) {
    if (chunk === litChunk) return;
    for (const [c, on] of [[litChunk, false], [chunk, true]]) {
        for (let i = c?.start ?? 0; c && i < c.start + c.items.length; i++) view.children[i]?.classList.toggle("reading", on);
    }
    litChunk = chunk;
    document.body.classList.toggle("speaking", chunk !== null);
    if (!chunk) return;
    caption.children[0].textContent = chunk.items.map((c) => TONE_MARK[c.tone] + c.spell).join("");
    caption.children[1].textContent = chunk.text;
}

function load(text) {
    if (!cache.has(text)) {
        const a = new Audio(`https://translate.google.com/translate_tts?ie=UTF-8&tl=ko&client=tw-ob&q=${encodeURIComponent(text)}`);
        a.preload = "auto";
        a.preservesPitch = a.mozPreservesPitch = a.webkitPreservesPitch = false;
        a.ready = new Promise((resolve, reject) => {
            a.addEventListener("canplaythrough", () => resolve(a), { once: true });
            a.addEventListener("error", () => (cache.delete(text), reject(new Error("TTS 로드 실패"))), { once: true });
        });
        a.ready.catch(() => {});
        cache.set(text, a);
    }
    return cache.get(text);
}

function prefetch() {
    cache = new Map(chunks.filter((c) => cache.has(c.text)).map((c) => [c.text, cache.get(c.text)]));
    chunks.forEach((c) => load(c.text));
}

function duration(a) {
    if (Number.isFinite(a.duration)) return a.duration;
    const b = a.buffered;
    return b.length ? b.end(b.length - 1) : NaN;
}

// 읽는 동안에는 글이 적힌 종이를 화면 가운데에 두고, 다 읽거나 멈출 때까지 화면을 붙잡아 둡니다
function lock(on) {
    document.documentElement.classList.toggle("locked", on);
    if (!on) return;
    input.blur();
    // 단추까지 한 화면에 들어오면 가운데에, 아니면 글이 자막에 가리지 않게 위쪽에 붙입니다
    const sheet = view.parentElement;
    const fits = sheet.offsetHeight + caption.offsetHeight + 32 <= innerHeight;
    (fits ? sheet : view).scrollIntoView({ block: fits ? "center" : "start" });
}

function stopAll() {
    session++;
    audio?.pause();
    audio = null;
    highlight();
    lock(false);
}

function playChunk(list, n, id, low) {
    if (id !== session) return;
    if (n >= list.length) return highlight(), lock(false);
    const { a, start, items, offsets, total } = list[n];
    audio = a;
    a.currentTime = 0;
    a.playbackRate = items[0].pitch;
    a.onended = () => playChunk(list, n + 1, id, low);
    a.play().catch((e) => {
        if (id === session) (error.textContent = `재생 실패: ${e.message}`), lock(false);
    });

    // currentTime은 브라우저에 따라 띄엄띄엄 갱신되므로 갱신 사이를 시계로 보간
    let lastTime = -1, lastStamp = 0, index = 0;
    const tick = (now) => {
        if (id !== session || a.ended) return;
        if (a.currentTime !== lastTime) (lastTime = a.currentTime), (lastStamp = now);
        const running = !a.paused && lastTime > 0 && a.readyState >= HTMLMediaElement.HAVE_FUTURE_DATA;
        const gap = running ? Math.min(MAX_GAP, (now - lastStamp) / 1000) : 0;
        const time = lastTime + gap * a.playbackRate;
        const span = (duration(a) - LEAD - TAIL) / total;
        if (span > 0) {
            const pos = (time - LEAD) / span;
            while (index + 1 < items.length && offsets[index + 1] <= pos) index++;
            const c = items[index];
            let pitch = c.pitch;
            if (c.tone === "LONG") {
                const end = offsets[index + 1] ?? total;
                const t = Math.min(1, Math.max(0, (pos - offsets[index]) / (end - offsets[index])));
                pitch = low + (c.pitch - low) * t;
            }
            const rate = a.playbackRate + (pitch - a.playbackRate) * SMOOTH;
            if (Math.abs(rate - a.playbackRate) > 0.005) a.playbackRate = rate;
            highlight(start + index);
        }
        requestAnimationFrame(tick);
    };
    requestAnimationFrame(tick);
}

async function speak() {
    stopAll();
    const id = session;
    if (!chars.length) return;
    const low = Math.min(...chars.map((c) => c.pitch));
    lock(true);
    const list = chunks.map((c) => ({ ...c, a: load(c.text) }));
    for (const { a } of list) {
        a.play().catch(() => {});
        a.pause();
    }
    try {
        await Promise.all(list.map((c) => c.a.ready));
        playChunk(list, 0, id, low);
    } catch (e) {
        if (id === session) (error.textContent = e.message), lock(false);
    }
}

input.addEventListener("input", () => {
    stopAll();
    render();
    clearTimeout(prefetchTimer);
    prefetchTimer = setTimeout(prefetch, PREFETCH_DELAY);
});
$("play").addEventListener("click", speak);
$("stop").addEventListener("click", stopAll);
caption.addEventListener("click", stopAll);
addEventListener("keydown", (e) => {
    if (e.key === "Escape") stopAll();
});

// 표지를 누르면 책이 펼쳐집니다
const cover = $("cover");
const openCover = () => cover.classList.add("open");
cover.addEventListener("click", openCover);
cover.addEventListener("keydown", (e) => {
    if (e.key === "Enter" || e.key === " ") openCover();
});
cover.focus();

render();
prefetch();
