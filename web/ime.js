// 옛한글 입력기: 한/글의 "두벌식 옛글" 처럼 두벌식 자판으로 옛한글을 칩니다
//
// - 자판은 KS X 5002 두벌식에 옛글자를 Shift 에 얹은 배열입니다
//   Shift+A ㅿ, Shift+D ㆁ, Shift+G ㆆ, Shift+K ㆍ, Shift+Z X C V B N 치두음·정치음 ᄼ ᄾ ᅎ ᅐ ᅔ ᅕ
//   Shift+I 거성(점 하나), Shift+U 상성(점 둘): 방금 친 글자에 방점을 붙입니다
//   Shift+F 끊기: 짓던 글자를 끝냅니다
// - 합용병서(ᄢ ᄠ ᄭ), 연서(ㅂ+ㅇ=ㅸ), 겹받침(ᇙ), 겹모음(ᆡ ᆢ)은 이어서 치면 한 글자로 묶입니다
//   받침 뒤에 모음이 오면 연서와 세 겹 병서는 통째로, 그 밖에는 마지막 낱자만 다음 글자로 넘어갑니다
// - 글자를 짓는 동안 Backspace 는 자모를 하나씩 지웁니다
// - Shift+Space 또는 한/영 키로 켜고 끕니다
//
// 글자는 parse 가 읽는 꼴로 적습니다: 현대 글자로 쓸 수 있으면 완성형, 아니면 첫가끝 자모를 잇대어 씁니다
// 방점은 글자 앞에 거성 "." 상성 ":" 으로 적습니다

// 자모 조합표: 키로 친 낱자들을 이은 문자열 → 첫가끝 자모 (유니코드 이름에서 뽑았습니다)
const INITIAL = {
    "ㄱ": "ᄀ", "ㄱㄱ": "ᄁ", "ㄴ": "ᄂ", "ㄷ": "ᄃ", "ㄷㄷ": "ᄄ", "ㄹ": "ᄅ", "ㅁ": "ᄆ", "ㅂ": "ᄇ", "ㅂㅂ": "ᄈ", "ㅅ": "ᄉ",
    "ㅅㅅ": "ᄊ", "ㅇ": "ᄋ", "ㅈ": "ᄌ", "ㅈㅈ": "ᄍ", "ㅊ": "ᄎ", "ㅋ": "ᄏ", "ㅌ": "ᄐ", "ㅍ": "ᄑ", "ㅎ": "ᄒ", "ㄴㄱ": "ᄓ",
    "ㄴㄴ": "ᄔ", "ㄴㄷ": "ᄕ", "ㄴㅂ": "ᄖ", "ㄷㄱ": "ᄗ", "ㄹㄴ": "ᄘ", "ㄹㄹ": "ᄙ", "ㄹㅎ": "ᄚ", "ㅁㅂ": "ᄜ", "ㅁㅇ": "ᄝ",
    "ㅂㄱ": "ᄞ", "ㅂㄴ": "ᄟ", "ㅂㄷ": "ᄠ", "ㅂㅅ": "ᄡ", "ㅂㅅㄱ": "ᄢ", "ㅂㅅㄷ": "ᄣ", "ㅂㅅㅂ": "ᄤ", "ㅂㅅㅅ": "ᄥ", "ㅂㅅㅈ": "ᄦ",
    "ㅂㅈ": "ᄧ", "ㅂㅊ": "ᄨ", "ㅂㅌ": "ᄩ", "ㅂㅍ": "ᄪ", "ㅂㅇ": "ᄫ", "ㅂㅂㅇ": "ᄬ", "ㅅㄱ": "ᄭ", "ㅅㄴ": "ᄮ", "ㅅㄷ": "ᄯ",
    "ㅅㄹ": "ᄰ", "ㅅㅁ": "ᄱ", "ㅅㅂ": "ᄲ", "ㅅㅂㄱ": "ᄳ", "ㅅㅅㅅ": "ᄴ", "ㅅㅇ": "ᄵ", "ㅅㅈ": "ᄶ", "ㅅㅊ": "ᄷ", "ㅅㅋ": "ᄸ",
    "ㅅㅌ": "ᄹ", "ㅅㅍ": "ᄺ", "ㅅㅎ": "ᄻ", "ㅿ": "ᅀ", "ㅇㄱ": "ᅁ", "ㅇㄷ": "ᅂ", "ㅇㅁ": "ᅃ", "ㅇㅂ": "ᅄ", "ㅇㅅ": "ᅅ",
    "ㅇㅿ": "ᅆ", "ㅇㅇ": "ᅇ", "ㅇㅈ": "ᅈ", "ㅇㅊ": "ᅉ", "ㅇㅌ": "ᅊ", "ㅇㅍ": "ᅋ", "ㆁ": "ᅌ", "ㅈㅇ": "ᅍ", "ㅊㅋ": "ᅒ",
    "ㅊㅎ": "ᅓ", "ㅍㅂ": "ᅖ", "ㅍㅇ": "ᅗ", "ㅎㅎ": "ᅘ", "ㆆ": "ᅙ", "ㄱㄷ": "ᅚ", "ㄴㅅ": "ᅛ", "ㄴㅈ": "ᅜ", "ㄴㅎ": "ᅝ",
    "ㄷㄹ": "ᅞ", "ᄼ": "ᄼ", "ᄼᄼ": "ᄽ", "ᄾ": "ᄾ", "ᄾᄾ": "ᄿ", "ᅎ": "ᅎ", "ᅎᅎ": "ᅏ", "ᅐ": "ᅐ", "ᅐᅐ": "ᅑ", "ᅔ": "ᅔ",
    "ᅕ": "ᅕ",
};

const MEDIAL = {
    "ㅏ": "ᅡ", "ㅐ": "ᅢ", "ㅑ": "ᅣ", "ㅒ": "ᅤ", "ㅓ": "ᅥ", "ㅔ": "ᅦ", "ㅕ": "ᅧ", "ㅖ": "ᅨ", "ㅗ": "ᅩ", "ㅗㅏ": "ᅪ",
    "ㅗㅐ": "ᅫ", "ㅗㅣ": "ᅬ", "ㅛ": "ᅭ", "ㅜ": "ᅮ", "ㅜㅓ": "ᅯ", "ㅜㅔ": "ᅰ", "ㅜㅣ": "ᅱ", "ㅠ": "ᅲ", "ㅡ": "ᅳ", "ㅡㅣ": "ᅴ",
    "ㅣ": "ᅵ", "ㅏㅗ": "ᅶ", "ㅏㅜ": "ᅷ", "ㅑㅗ": "ᅸ", "ㅑㅛ": "ᅹ", "ㅓㅗ": "ᅺ", "ㅓㅜ": "ᅻ", "ㅓㅡ": "ᅼ", "ㅕㅗ": "ᅽ",
    "ㅕㅜ": "ᅾ", "ㅗㅓ": "ᅿ", "ㅗㅔ": "ᆀ", "ㅗㅖ": "ᆁ", "ㅗㅗ": "ᆂ", "ㅗㅜ": "ᆃ", "ㅛㅑ": "ᆄ", "ㅛㅒ": "ᆅ", "ㅛㅕ": "ᆆ",
    "ㅛㅗ": "ᆇ", "ㅛㅣ": "ᆈ", "ㅜㅏ": "ᆉ", "ㅜㅐ": "ᆊ", "ㅜㅓㅡ": "ᆋ", "ㅜㅖ": "ᆌ", "ㅜㅜ": "ᆍ", "ㅠㅏ": "ᆎ", "ㅠㅓ": "ᆏ",
    "ㅠㅔ": "ᆐ", "ㅠㅕ": "ᆑ", "ㅠㅖ": "ᆒ", "ㅠㅜ": "ᆓ", "ㅠㅣ": "ᆔ", "ㅡㅜ": "ᆕ", "ㅡㅡ": "ᆖ", "ㅡㅣㅜ": "ᆗ", "ㅣㅏ": "ᆘ",
    "ㅣㅑ": "ᆙ", "ㅣㅗ": "ᆚ", "ㅣㅜ": "ᆛ", "ㅣㅡ": "ᆜ", "ㅣㆍ": "ᆝ", "ㆍ": "ᆞ", "ㆍㅓ": "ᆟ", "ㆍㅜ": "ᆠ", "ㆍㅣ": "ᆡ",
    "ㆍㆍ": "ᆢ", "ㅏㅡ": "ᆣ", "ㅑㅜ": "ᆤ", "ㅕㅑ": "ᆥ", "ㅗㅑ": "ᆦ", "ㅗㅒ": "ᆧ", "ㅏㅣ": "ᅢ", "ㅑㅣ": "ᅤ", "ㅓㅣ": "ᅦ",
    "ㅕㅣ": "ᅨ", "ㅗㅏㅣ": "ᅫ", "ㅜㅓㅣ": "ᅰ", "ㅗㅓㅣ": "ᆀ", "ㅗㅕㅣ": "ᆁ", "ㅛㅑㅣ": "ᆅ", "ㅜㅏㅣ": "ᆊ", "ㅜㅕㅣ": "ᆌ", "ㅠㅓㅣ": "ᆐ",
    "ㅠㅕㅣ": "ᆒ", "ㅗㅑㅣ": "ᆧ",
};

const FINAL = {
    "ㄱ": "ᆨ", "ㄱㄱ": "ᆩ", "ㄱㅅ": "ᆪ", "ㄴ": "ᆫ", "ㄴㅈ": "ᆬ", "ㄴㅎ": "ᆭ", "ㄷ": "ᆮ", "ㄹ": "ᆯ", "ㄹㄱ": "ᆰ", "ㄹㅁ": "ᆱ",
    "ㄹㅂ": "ᆲ", "ㄹㅅ": "ᆳ", "ㄹㅌ": "ᆴ", "ㄹㅍ": "ᆵ", "ㄹㅎ": "ᆶ", "ㅁ": "ᆷ", "ㅂ": "ᆸ", "ㅂㅅ": "ᆹ", "ㅅ": "ᆺ", "ㅅㅅ": "ᆻ",
    "ㅇ": "ᆼ", "ㅈ": "ᆽ", "ㅊ": "ᆾ", "ㅋ": "ᆿ", "ㅌ": "ᇀ", "ㅍ": "ᇁ", "ㅎ": "ᇂ", "ㄱㄹ": "ᇃ", "ㄱㅅㄱ": "ᇄ", "ㄴㄱ": "ᇅ",
    "ㄴㄷ": "ᇆ", "ㄴㅅ": "ᇇ", "ㄴㅿ": "ᇈ", "ㄴㅌ": "ᇉ", "ㄷㄱ": "ᇊ", "ㄷㄹ": "ᇋ", "ㄹㄱㅅ": "ᇌ", "ㄹㄴ": "ᇍ", "ㄹㄷ": "ᇎ",
    "ㄹㄷㅎ": "ᇏ", "ㄹㄹ": "ᇐ", "ㄹㅁㄱ": "ᇑ", "ㄹㅁㅅ": "ᇒ", "ㄹㅂㅅ": "ᇓ", "ㄹㅂㅎ": "ᇔ", "ㄹㅂㅇ": "ᇕ", "ㄹㅅㅅ": "ᇖ", "ㄹㅿ": "ᇗ",
    "ㄹㅋ": "ᇘ", "ㄹㆆ": "ᇙ", "ㅁㄱ": "ᇚ", "ㅁㄹ": "ᇛ", "ㅁㅂ": "ᇜ", "ㅁㅅ": "ᇝ", "ㅁㅅㅅ": "ᇞ", "ㅁㅿ": "ᇟ", "ㅁㅊ": "ᇠ",
    "ㅁㅎ": "ᇡ", "ㅁㅇ": "ᇢ", "ㅂㄹ": "ᇣ", "ㅂㅍ": "ᇤ", "ㅂㅎ": "ᇥ", "ㅂㅇ": "ᇦ", "ㅅㄱ": "ᇧ", "ㅅㄷ": "ᇨ", "ㅅㄹ": "ᇩ",
    "ㅅㅂ": "ᇪ", "ㅿ": "ᇫ", "ㅇㄱ": "ᇬ", "ㅇㄱㄱ": "ᇭ", "ㅇㅇ": "ᇮ", "ㅇㅋ": "ᇯ", "ㆁ": "ᇰ", "ㆁㅅ": "ᇱ", "ㆁㅿ": "ᇲ",
    "ㅍㅂ": "ᇳ", "ㅍㅇ": "ᇴ", "ㅎㄴ": "ᇵ", "ㅎㄹ": "ᇶ", "ㅎㅁ": "ᇷ", "ㅎㅂ": "ᇸ", "ㆆ": "ᇹ", "ㄱㄴ": "ᇺ", "ㄱㅂ": "ᇻ",
    "ㄱㅊ": "ᇼ", "ㄱㅋ": "ᇽ", "ㄱㅎ": "ᇾ", "ㄴㄴ": "ᇿ",
};

// 키 → [그냥, Shift] 낱자. 방점 키는 TONE 으로 따로 다룹니다
const LAYOUT = {
    KeyQ: ["ㅂ", "ㅂㅂ"], KeyW: ["ㅈ", "ㅈㅈ"], KeyE: ["ㄷ", "ㄷㄷ"], KeyR: ["ㄱ", "ㄱㄱ"], KeyT: ["ㅅ", "ㅅㅅ"],
    KeyY: ["ㅛ", "ㅛ"], KeyU: ["ㅕ", ":"], KeyI: ["ㅑ", "."], KeyO: ["ㅐ", "ㅒ"], KeyP: ["ㅔ", "ㅖ"],
    KeyA: ["ㅁ", "ㅿ"], KeyS: ["ㄴ", "ㄴ"], KeyD: ["ㅇ", "ㆁ"], KeyF: ["ㄹ", "끊기"], KeyG: ["ㅎ", "ㆆ"],
    KeyH: ["ㅗ", "ㅗ"], KeyJ: ["ㅓ", "ㅓ"], KeyK: ["ㅏ", "ㆍ"], KeyL: ["ㅣ", "ㅣ"],
    KeyZ: ["ㅋ", "ᄼ"], KeyX: ["ㅌ", "ᄾ"], KeyC: ["ㅊ", "ᅎ"], KeyV: ["ㅍ", "ᅐ"], KeyB: ["ㅠ", "ᅔ"], KeyN: ["ㅜ", "ᅕ"], KeyM: ["ㅡ", "ㅡ"],
};
const TONE = { ".": "거성", ":": "상성" };
// 짓던 글자를 끝내고 다음 낱자부터 새 글자로 칩니다 (가 + 끊기 + ㅅㄱㅏ = 가ᄭᅡ)
const BREAK = "끊기";
const VOWELS = new Set("ㅏㅐㅑㅒㅓㅔㅕㅖㅗㅛㅜㅠㅡㅣㆍ");
// 낱자 이름표: 키 하나가 두 낱자(쌍자음)일 때 보여 줄 글자
const LABEL = { "ㄱㄱ": "ㄲ", "ㄷㄷ": "ㄸ", "ㅂㅂ": "ㅃ", "ㅅㅅ": "ㅆ", "ㅈㅈ": "ㅉ", ".": "거성 ·", ":": "상성 :" };

const ime = (() => {
    const input = document.getElementById("input");
    const toggle = document.getElementById("ime");
    const pad = document.getElementById("keypad");
    const padToggle = document.getElementById("keypad-toggle");

    let on = localStorage.getItem("ime") !== "off";
    // 짓고 있는 글자: 글 안의 자리, 적어 둔 글자, 지금까지 친 낱자들, Backspace 로 되돌아갈 이전 상태들
    let comp = null;
    // 방금 다 지은 글자: 방점을 붙일 자리
    let last = null;

    const join = (keys) => keys.join("");
    const empty = () => ({ cho: [], jung: [], tail: [] });

    // 가운뎃소리 뒤에 친 닿소리들(tail)은 받침이 될지 다음 글자의 첫소리가 될지 모음이 올 때까지 미뤄 둡니다
    // 나눌 수 있는 자리: 앞은 받침으로, 뒤는 첫소리로 쓸 수 있어야 합니다
    function splits(tail) {
        const out = [];
        for (let k = tail.length; k >= 0; k--) {
            const f = tail.slice(0, k), r = tail.slice(k);
            if ((!f.length || FINAL[join(f)]) && (!r.length || INITIAL[join(r)])) out.push([f, r]);
        }
        return out;
    }
    // 모음이 오면: 연서(ㅸ ᄝ ᄬ ᅗ)와 세 겹 병서(ᄢ ᄣ ᄤ ᄦ)는 통째로, 그 밖에는 마지막 낱자만 다음 글자로 넘깁니다
    const CARRY = new Set(["ㅂㅇ", "ㅁㅇ", "ㅂㅂㅇ", "ㅍㅇ", "ㅂㅅㄱ", "ㅂㅅㄷ", "ㅂㅅㅂ", "ㅂㅅㅈ"]);
    function carry(tail) {
        const ways = splits(tail).filter(([, r]) => r.length);
        return ways.find(([, r]) => CARRY.has(join(r))) ?? ways.find(([, r]) => r.length === 1) ?? ways[0];
    }

    function initial(cho) {
        // 첫소리만 있으면 낱자 꼴(ㄱ ㄲ ㅿ)로, 낱자 꼴이 없는 병서(ᄢ)는 첫가끝 첫소리로 보여 줍니다
        if (cho.length === 1) return LABEL[cho[0]] ?? (cho[0] >= "\u3131" ? cho[0] : INITIAL[cho[0]]);
        return INITIAL[join(cho)];
    }

    function syllable(cho, jung, fin) {
        if (!jung.length) return initial(cho);
        const m = MEDIAL[join(jung)];
        if (!cho.length) return jung.length === 1 ? jung[0] : "\u115F" + m;
        const i = INITIAL[join(cho)], f = fin.length ? FINAL[join(fin)] : "";
        const ic = i.codePointAt(0), mc = m.codePointAt(0), fc = f ? f.codePointAt(0) : 0x11A7;
        if (ic <= 0x1112 && mc <= 0x1175 && fc <= 0x11C2) return String.fromCodePoint(0xAC00 + ((ic - 0x1100) * 21 + (mc - 0x1161)) * 28 + (fc - 0x11A7));
        return i + m + f;
    }

    // 지금 짓는 글자를 보여 줄 때는 받침을 될 수 있는 대로 길게 잡습니다
    function render({ cho, jung, tail }) {
        const [f, r] = splits(tail)[0];
        return syllable(cho, jung, f) + (r.length ? initial(r) : "");
    }

    // 낱자 하나를 더 쳤을 때: [지금 글자의 새 상태, 새로 시작할 글자의 상태, 새 글자에 다시 칠 낱자]
    function feed(s, key) {
        const fresh = (part) => ({ ...empty(), [part]: [key] });
        const done = (st) => { const [f, r] = splits(st.tail)[0]; return [{ ...st, tail: f }, r]; };
        if (!VOWELS.has(key)) {
            if (!s.cho.length && !s.jung.length) return [fresh("cho"), null];
            if (!s.jung.length) return INITIAL[join([...s.cho, key])] ? [{ ...s, cho: [...s.cho, key] }, null] : [s, fresh("cho")];
            if (!s.cho.length) return [s, fresh("cho")];
            if (splits([...s.tail, key]).length) return [{ ...s, tail: [...s.tail, key] }, null];
            const [now, r] = done(s);
            return r.length ? [now, { ...empty(), cho: r }, key] : [now, fresh("cho")];
        }
        if (!s.jung.length) return [{ ...s, jung: [key] }, null];
        if (!s.tail.length) return MEDIAL[join([...s.jung, key])] ? [{ ...s, jung: [...s.jung, key] }, null] : [s, fresh("jung")];
        const way = carry(s.tail);
        if (!way) return [done(s)[0], fresh("jung")];
        return [{ ...s, tail: way[0] }, { ...empty(), cho: way[1], jung: [key] }];
    }

    function replace(start, end, text) {
        input.setRangeText(text, start, end, "end");
        input.dispatchEvent(new Event("input"));
    }

    // 글이 입력기 밖에서 바뀌었거나 커서가 옮겨졌으면 짓던 글자를 놓습니다
    function check() {
        const at = input.selectionStart;
        if (comp && !(at === input.selectionEnd && at === comp.start + comp.text.length && input.value.slice(comp.start, at) === comp.text)) comp = null;
        if (last && !(at === input.selectionEnd && at === last.end && input.value.slice(last.start, last.end) === last.text)) last = null;
    }

    function commit() {
        if (comp && comp.text) last = { start: comp.start, end: comp.start + comp.text.length, text: comp.text };
        comp = null;
    }

    function write(state, history) {
        const text = render(state);
        replace(comp.start, comp.start + comp.text.length, text);
        comp = { ...comp, text, state, history };
    }

    function press(key) {
        check();
        if (key in TONE) return tone(key);
        if (key === BREAK) return commit();
        if (input.selectionStart !== input.selectionEnd) replace(input.selectionStart, input.selectionEnd, "");
        if (!comp) comp = { start: input.selectionStart, text: "", state: empty(), history: [] };
        const [now, next, again] = feed(comp.state, key);
        write(now, [...comp.history, comp.state]);
        if (next) {
            commit();
            comp = { start: input.selectionStart, text: "", state: empty(), history: [] };
            write(next, [empty()]);
            if (again) return press(again);
        }
        last = null;
    }

    // 방점은 방금 친 글자 앞에 붙이고, 이미 있으면 바꿉니다
    function tone(mark) {
        commit();
        const target = last;
        if (!target) return replace(input.selectionStart, input.selectionEnd, mark);
        const before = input.value[target.start - 1];
        if (before in TONE) replace(target.start - 1, target.start, mark);
        else replace(target.start, target.start, mark);
        const shift = before in TONE ? 0 : 1;
        input.setSelectionRange(target.end + shift, target.end + shift);
        last = { start: target.start + shift, end: target.end + shift, text: target.text };
    }

    function backspace() {
        check();
        if (!comp || !comp.history.length) return false;
        const history = comp.history.slice(0, -1);
        const state = comp.history[comp.history.length - 1];
        if (!state.cho.length && !state.jung.length && !state.tail.length) {
            replace(comp.start, comp.start + comp.text.length, "");
            comp = null;
        } else write(state, history);
        return true;
    }

    function setOn(value) {
        on = value;
        commit();
        localStorage.setItem("ime", on ? "on" : "off");
        toggle.textContent = on ? "옛한글 입력: 켜짐" : "옛한글 입력: 꺼짐";
        toggle.setAttribute("aria-pressed", on);
    }

    input.addEventListener("keydown", (e) => {
        if ((e.code === "Space" && e.shiftKey && !e.ctrlKey && !e.metaKey && !e.altKey) || e.key === "HangulMode") {
            e.preventDefault();
            return setOn(!on);
        }
        if (!on) return;
        // 운영체제의 한글 입력기가 켜져 있으면 키를 가로챌 수 없으므로 그대로 둡니다
        if (e.isComposing || e.key === "Process") return commit();
        if (e.ctrlKey || e.metaKey || e.altKey) return commit();
        if (e.key === "Backspace") {
            if (backspace()) e.preventDefault();
            return;
        }
        const keys = LAYOUT[e.code];
        if (!keys) {
            if (e.key !== "Shift" && e.key !== "CapsLock") commit(), (last = null);
            return;
        }
        e.preventDefault();
        press(keys[e.shiftKey ? 1 : 0]);
    });
    // 글자를 치는 중이 아닌 다른 바뀜(붙여넣기, 지우기, 클릭으로 커서 옮기기)은 짓던 글자를 놓게 합니다
    input.addEventListener("pointerdown", () => ((comp = null), (last = null)));
    input.addEventListener("blur", commit);
    toggle.addEventListener("click", () => setOn(!on));
    setOn(on);

    // 화면 자판: 휴대폰처럼 물리 자판이 없을 때 씁니다. 켜 두면 휴대폰의 자판은 뜨지 않게 합니다
    let shift = false;
    const ROWS = [
        ["KeyQ", "KeyW", "KeyE", "KeyR", "KeyT", "KeyY", "KeyU", "KeyI", "KeyO", "KeyP"],
        ["KeyA", "KeyS", "KeyD", "KeyF", "KeyG", "KeyH", "KeyJ", "KeyK", "KeyL"],
        ["Shift", "KeyZ", "KeyX", "KeyC", "KeyV", "KeyB", "KeyN", "KeyM", "Backspace"],
        ["거성", "상성", "Comma", "Space", "Enter"],
    ];
    const NAMES = { Shift: "Shift", Backspace: "지우기", Comma: ",", Space: "띄어쓰기", Enter: "줄바꿈", 거성: "거성 ·", 상성: "상성 :" };

    function draw() {
        pad.innerHTML = ROWS.map((row) => `<div>${row.map((code) => {
            const key = LAYOUT[code]?.[shift ? 1 : 0];
            const label = NAMES[code] ?? LABEL[key] ?? key;
            const old = shift && LAYOUT[code] && LAYOUT[code][0] !== LAYOUT[code][1];
            return `<button type="button" data-code="${code}" class="${old ? "old" : ""}${code === "Shift" && shift ? " on" : ""}">${label}</button>`;
        }).join("")}</div>`).join("");
    }

    function tap(code) {
        if (!on) setOn(true);
        if (code === "Shift") return (shift = !shift), draw();
        if (code === "Backspace") {
            if (!backspace()) {
                check();
                const s = input.selectionStart, e = input.selectionEnd;
                if (s !== e) replace(s, e, "");
                else if (s > 0) replace(s - [...input.value.slice(0, s)].slice(-1)[0].length, s, "");
                comp = last = null;
            }
        } else if (code === "거성" || code === "상성") press(code === "거성" ? "." : ":");
        else if (code in { Comma: 1, Space: 1, Enter: 1 }) {
            commit();
            last = null;
            replace(input.selectionStart, input.selectionEnd, { Comma: ",", Space: " ", Enter: "\n" }[code]);
        } else press(LAYOUT[code][shift ? 1 : 0]);
        if (shift && code !== "Backspace") (shift = false), draw();
    }

    // 단추를 눌러도 글 칸의 커서가 그대로 있도록 눌림에서 초점을 빼앗지 않습니다
    pad.addEventListener("pointerdown", (e) => e.preventDefault());
    pad.addEventListener("click", (e) => {
        const b = e.target.closest("button");
        if (b) tap(b.dataset.code);
    });
    padToggle.addEventListener("click", () => {
        const open = pad.hidden;
        pad.hidden = !open;
        padToggle.setAttribute("aria-expanded", open);
        input.inputMode = open ? "none" : "";
        if (open) draw(), input.focus({ preventScroll: true });
    });

    return { press, tone, backspace, setOn, state: () => ({ comp, last }) };
})();
