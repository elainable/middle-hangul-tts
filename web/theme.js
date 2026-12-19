// 고르기 전에는 시스템의 밝기를 따르고, 고른 뒤에는 그것을 기억합니다
function setTheme(dark) {
    document.documentElement.classList.toggle("dark", dark);
    document.getElementById("theme").textContent = dark ? "밝게" : "어둡게";
}

document.getElementById("theme").addEventListener("click", () => {
    const dark = !document.documentElement.classList.contains("dark");

    localStorage.setItem("theme", dark ? "dark" : "light");
    setTheme(dark);
});

{
    const picked = localStorage.getItem("theme");

    setTheme(picked ? picked === "dark" : matchMedia("(prefers-color-scheme: dark)").matches);
}
