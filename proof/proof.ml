let chr c =
  let b = Buffer.create 4 in
  Buffer.add_utf_8_uchar b (Uchar.of_int c);
  Buffer.contents b

let code s =
  Uchar.to_int (Uchar.utf_decode_uchar (String.get_utf_8_uchar s 0))

let none = ""

let syllable_base = code "가"
let initial_base = code "ᄀ"
let medial_base = code "ᅡ"
let final_base = code "ᆨ"

let initial_last = code "ᅞ"
let medial_last = code "ᆧ"
let final_last = code "ᇿ"

let phi i m f =
  28 * (21 * i + m) + f

let psi n =
  let q = n / 28 in
  (q / 21, q mod 21, n mod 28)

let translate c =
  match c with
  | "ᅀ" -> "ᄋ"
  | "ᄫ" -> "ᄋ"
  | "ᅌ" -> "ᄋ"
  | "ᅙ" -> "ᄋ"
  | "ᅇ" -> "ᄋ"
  | "ᄡ" -> "ᄊ"
  | "ᄲ" -> "ᄈ"
  | "ᄭ" -> "ᄁ"
  | "ᄯ" -> "ᄄ"
  | "ᄶ" -> "ᄍ"
  | "ᆞ" -> "ᅡ"
  | "ᆢ" -> "ᅣ"
  | "ᆡ" -> "ᅢ"
  | "ᇫ" -> "ᆺ"
  | "ᇰ" -> "ᆼ"
  | "ᇙ" -> "ᆯ"
  | _ -> c

let is_drop c =
  c = "ᇹ"

let translate_final c =
  if is_drop c then none
  else translate c

let onset f =
  match f with
  | "ᆨ" -> "ᄀ"
  | "ᆩ" -> "ᄁ"
  | "ᆫ" -> "ᄂ"
  | "ᆮ" -> "ᄃ"
  | "ᆯ" -> "ᄅ"
  | "ᆷ" -> "ᄆ"
  | "ᆸ" -> "ᄇ"
  | "ᆺ" -> "ᄉ"
  | "ᆻ" -> "ᄊ"
  | "ᆽ" -> "ᄌ"
  | "ᆾ" -> "ᄎ"
  | "ᆿ" -> "ᄏ"
  | "ᇀ" -> "ᄐ"
  | "ᇁ" -> "ᄑ"
  | "ᇂ" -> "ᄒ"
  | "ᆪ" -> "ᄉ"
  | "ᆬ" -> "ᄌ"
  | "ᆭ" -> "ᄒ"
  | "ᆰ" -> "ᄀ"
  | "ᆱ" -> "ᄆ"
  | "ᆲ" -> "ᄇ"
  | "ᆳ" -> "ᄉ"
  | "ᆴ" -> "ᄐ"
  | "ᆵ" -> "ᄑ"
  | "ᆶ" -> "ᄒ"
  | "ᆹ" -> "ᄉ"
  | _ -> none

let remain f =
  match f with
  | "ᆪ" -> "ᆨ"
  | "ᆬ" -> "ᆫ"
  | "ᆭ" -> "ᆫ"
  | "ᆰ" -> "ᆯ"
  | "ᆱ" -> "ᆯ"
  | "ᆲ" -> "ᆯ"
  | "ᆳ" -> "ᆯ"
  | "ᆴ" -> "ᆯ"
  | "ᆵ" -> "ᆯ"
  | "ᆶ" -> "ᆯ"
  | "ᆹ" -> "ᆸ"
  | _ -> none

let link (i1, m1, f1) (i2, m2, f2) =
  if i2 = "ᄋ" && onset f1 <> none then
    ((i1, m1, remain f1), (onset f1, m2, f2))
  else
    ((i1, m1, f1), (i2, m2, f2))

let index c base count =
  if c = none then -1
  else
    let k = code c - base in
    if k >= 0 && k < count then k
    else -1

let final_at f =
  if f = 0 then none
  else chr (final_base + f - 1)

let fuse (i, m, f) =
  let ik = index i initial_base 19 in
  let mk = index m medial_base 21 in
  let fk = if f = none then 0 else index f final_base 27 + 1 in
  if ik < 0 || mk < 0 || (f <> none && fk = 0) then none
  else chr (syllable_base + phi ik mk fk)

let split s =
  let (i, m, f) = psi (code s - syllable_base) in
  (chr (initial_base + i), chr (medial_base + m), final_at f)

let translate_syllable (i, m, f) =
  (translate i, translate m, translate_final f)

let modern s =
  fuse (translate_syllable s)

let speak = ref "build/proof_speak"

let count = ref 0
let fails = ref 0
let first = ref ""
let all_ok = ref true

let inputs = ref []
let wants = ref []

let pass () =
  incr count

let fail why =
  incr count;
  incr fails;
  if !first = "" then first := why

let report name total =
  if !fails > 0 then
    Printf.printf "%s: 반례 %d가지, 첫 반례: %s\n%!" name !fails !first
  else if !count <> total then
    Printf.printf "%s: 경우의 수가 맞지 않는다: %d / %d\n%!" name !count total
  else
    Printf.printf "%s: %d가지 경우 모두 통과\n%!" name !count;

  if !fails > 0 || !count <> total then all_ok := false;
  count := 0;
  fails := 0;
  first := ""

let show s =
  if s = none then "오류"
  else "'" ^ s ^ "'"

let range a b =
  Array.init (b - a + 1) (fun k -> chr (a + k))

let ruled a =
  Array.of_list (List.filter (fun c -> translate c <> c || is_drop c) (Array.to_list a))

let modern_initials = range initial_base (initial_base + 18)
let modern_medials = range medial_base (medial_base + 20)
let modern_finals = Array.append [| none |] (range final_base (final_base + 26))

let old_initials = range initial_base initial_last
let old_medials = range medial_base medial_last
let old_finals = Array.append [| none |] (range final_base final_last)

let supported_initials = Array.append modern_initials (ruled old_initials)
let supported_medials = Array.append modern_medials (ruled old_medials)
let supported_finals = Array.append modern_finals (ruled old_finals)

let syllables = range syllable_base (syllable_base + 11171)

let each3 is ms fs f =
  Array.iter (fun i -> Array.iter (fun m -> Array.iter (fun x -> f i m x) fs) ms) is

let size3 is ms fs =
  Array.length is * Array.length ms * Array.length fs

let read_line line =
  if String.length line > 0 && line.[0] = '=' then String.sub line 1 (String.length line - 1)
  else none

let speech texts =
  let in_file = Filename.temp_file "proof" ".in" in
  let out_file = Filename.temp_file "proof" ".out" in

  let oc = open_out_bin in_file in
  Array.iter (fun s -> output_string oc s; output_char oc '\n') texts;
  close_out oc;

  let cmd = Printf.sprintf "%s < %s > %s" (Filename.quote !speak) (Filename.quote in_file) (Filename.quote out_file) in
  if Sys.command cmd <> 0 then failwith "변환기가 실패했다";

  let ic = open_in_bin out_file in
  let res = Array.map (fun _ -> read_line (input_line ic)) texts in
  close_in ic;
  Sys.remove in_file;
  Sys.remove out_file;
  res

let add input want =
  inputs := input :: !inputs;
  wants := want :: !wants

let against can_fail =
  let ins = Array.of_list (List.rev !inputs) in
  let ws = Array.of_list (List.rev !wants) in
  let gots = speech ins in
  inputs := [];
  wants := [];

  for k = 0 to Array.length ins - 1 do
    if gots.(k) = ws.(k) && (can_fail || gots.(k) <> none) then pass ()
    else fail (Printf.sprintf "'%s' 변환기 %s, 정리 %s" ins.(k) (show gots.(k)) (show ws.(k)))
  done

let check_formula () =
  for i = 0 to 18 do
    for m = 0 to 20 do
      for f = 0 to 27 do
        let n = phi i m f in
        if n >= 0 && n <= 11171 && psi n = (i, m, f) then pass ()
        else fail (Printf.sprintf "ψ(φ(%d, %d, %d)) <> (%d, %d, %d)" i m f i m f)
      done
    done
  done;

  for n = 0 to 11171 do
    let (i, m, f) = psi n in
    if i >= 0 && i < 19 && m >= 0 && m < 21 && f >= 0 && f < 28 && phi i m f = n then pass ()
    else fail (Printf.sprintf "φ(ψ(%d)) = %d" n (phi i m f))
  done;

  report "정리 1, 식" (2 * 11172)

let check_program () =
  for i = 0 to 18 do
    for m = 0 to 20 do
      for f = 0 to 27 do
        add (chr (initial_base + i) ^ chr (medial_base + m) ^ final_at f) (chr (syllable_base + phi i m f))
      done
    done
  done;

  Array.iter (fun s -> add s s) syllables;
  against false;
  report "정리 1, 변환기" (2 * 11172)

let twice name texts =
  let once = speech texts in
  let again = speech once in
  for k = 0 to Array.length texts - 1 do
    if once.(k) <> none && once.(k) = again.(k) then pass ()
    else fail (Printf.sprintf "'%s' 한 번 %s, 두 번 %s" texts.(k) (show once.(k)) (show again.(k)))
  done;

  report name (Array.length texts)

let check_idempotent () =
  let texts = ref [] in
  each3 supported_initials supported_medials supported_finals (fun i m f ->
    texts := (i ^ m ^ f) :: !texts
  );

  twice "정리 2" (Array.of_list (List.rev !texts))

let check_success () =
  let convertible = ref 0 in
  each3 old_initials old_medials old_finals (fun i m f ->
    let want = modern (i, m, f) in
    if want <> none then incr convertible;
    add (i ^ m ^ f) want
  );

  against true;
  report "정리 3" (size3 old_initials old_medials old_finals);

  if !convertible = 22272 then pass ()
  else fail (Printf.sprintf "변환되는 음절이 %d가지" !convertible);
  report "정리 3, 개수" 1

let add_link input p q =
  let (p, q) = link (translate_syllable p) (translate_syllable q) in
  let x = fuse p in
  let y = fuse q in
  if x = none || y = none then add input none
  else add input (x ^ y)

let check_link () =
  Array.iter (fun a ->
    Array.iter (fun i ->
      let b = fuse (i, "ᅡ", none) in
      add_link (a ^ b) (split a) (split b)
    ) modern_initials
  ) syllables;

  Array.iter (fun f ->
    let a = fuse ("ᄀ", "ᅡ", f) in
    Array.iter (fun b -> add_link (a ^ b) (split a) (split b)) syllables
  ) modern_finals;

  against false;
  report "정리 4" (11172 * 19 + 28 * 11172)

let pairs () =
  let res = ref [] in
  Array.iter (fun f ->
    Array.iter (fun i ->
      res := (("ᄀ", "ᅡ", f), (i, "ᅡ", none)) :: !res
    ) supported_initials
  ) supported_finals;
  List.rev !res

let text (i, m, f) =
  i ^ m ^ f

let check_mixed () =
  List.iter (fun (p, q) -> add_link (text p ^ text q) p q) (pairs ());
  against false;
  report "정리 5" (Array.length supported_finals * Array.length supported_initials)

let check_text () =
  twice "정리 6" (Array.of_list (List.map (fun (p, q) -> text p ^ text q) (pairs ())))

let () =
  if Array.length Sys.argv > 1 then speak := Sys.argv.(1);

  check_formula ();
  check_program ();
  check_idempotent ();
  check_success ();
  check_link ();
  check_mixed ();
  check_text ();

  if not !all_ok then exit 1
