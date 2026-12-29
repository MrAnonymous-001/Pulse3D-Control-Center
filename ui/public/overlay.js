function show(title, detail) {
  const card = document.getElementById("card");
  document.getElementById("t").textContent = title;
  document.getElementById("d").textContent = detail;
  card.className = "";
  void card.offsetWidth;
  card.className = "on";
}
