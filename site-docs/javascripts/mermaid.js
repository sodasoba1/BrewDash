document.addEventListener("DOMContentLoaded", () => {
  if (window.mermaid) {
    window.mermaid.initialize({
      startOnLoad: true,
      theme: "dark",
      securityLevel: "strict",
      themeVariables: {
        darkMode: true,
        background: "#282a36",
        primaryColor: "#44475a",
        primaryTextColor: "#f8f8f2",
        primaryBorderColor: "#bd93f9",
        lineColor: "#8be9fd",
        secondaryColor: "#343746",
        tertiaryColor: "#303341",
        fontFamily: "Inter, sans-serif"
      }
    });
  }
});
