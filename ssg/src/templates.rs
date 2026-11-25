use crate::config::*;

pub struct Page {
    pub title: String,
    pub path: String,
    pub body_class: Option<String>,
    pub math: bool,
    pub content: String,
}

const ESSAY_TOC: &str = r#"<nav class="essay-toc" aria-label="On this page" hidden>
  <p class="essay-toc-title">Contents</p>
  <ol class="essay-toc-list"></ol>
</nav>
<script>
(function () {
  var body = document.querySelector('.essay-body');
  var nav = document.querySelector('.essay-toc');
  if (!body || !nav) return;
  var headings = body.querySelectorAll('h2, h3');
  if (headings.length < 2) return;
  var list = nav.querySelector('.essay-toc-list');
  headings.forEach(function (heading, index) {
    if (!heading.id) heading.id = 'section-' + index;
    var li = document.createElement('li');
    li.className = 'essay-toc-' + heading.tagName.toLowerCase();
    var a = document.createElement('a');
    a.href = '#' + heading.id;
    a.textContent = heading.textContent.trim();
    li.appendChild(a);
    list.appendChild(li);
  });
  nav.hidden = false;
})();
</script>
"#;

const MATHJAX: &str = r#"<script>
  window.MathJax = {
    tex: {
      inlineMath: [['$', '$'], ['\\(', '\\)']],
      displayMath: [['$$', '$$'], ['\\[', '\\]']],
      processEscapes: true,
      processEnvironments: true,
      tags: 'ams'
    },
    options: {
      skipHtmlTags: ['script', 'noscript', 'style', 'textarea', 'pre', 'code']
    },
    svg: { fontCache: 'global' }
  };
</script>
<script src="https://cdn.jsdelivr.net/npm/mathjax@3/es5/tex-svg.js" async></script>
"#;

pub fn page(p: &Page) -> String {
    let title_tag = if p.path == "/about/" {
        format!("{} · {}", p.title, NAME)
    } else {
        "chris leung".to_string()
    };
    let body_class = p
        .body_class
        .as_ref()
        .map(|c| format!(" class=\"{}\"", c))
        .unwrap_or_default();
    let mathjax = if p.math { MATHJAX } else { "" };
    let nav_link = |path: &str, label: &str, active: bool| {
        if active {
            format!("<a class=\"is-active\" href=\"{}\" aria-current=\"page\">{}</a>", path, label)
        } else {
            format!("<a href=\"{}\">{}</a>", path, label)
        }
    };
    let home = nav_link("/", NAME, p.path == "/");
    let nav = [
        nav_link("/about/", "About", p.path == "/about/"),
        nav_link("/essays/", "Essays", p.path.starts_with("/essays/")),
        nav_link("/links/", "Recs", p.path.starts_with("/links/")),
        nav_link("/contact/", "Contact", p.path.starts_with("/contact/")),
    ]
    .join("\n        ");

    format!(
        r#"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{title_tag}</title>
  <meta name="description" content="{description}">
  <link rel="canonical" href="{url}{path}">
  <link rel="icon" href="/assets/favicon.svg" type="image/svg+xml" sizes="any">
  <link rel="stylesheet" href="/assets/css/style.css">
  <link type="application/atom+xml" rel="alternate" href="/feed/essays.xml" title="{site_title} — Essays">
  <script>
    try {{
      const savedTheme = localStorage.getItem('theme');
      if (savedTheme === 'dark' || savedTheme === 'light') document.documentElement.dataset.theme = savedTheme;
    }} catch {{}}
  </script>
  {mathjax}</head>
<body{body_class}>
  <header class="site-header">
    <nav class="site-nav" aria-label="Main navigation">
      <div class="site-brand">{home}</div>
      <div class="site-links">
        {nav}
        <button class="theme-toggle" type="button" aria-label="Dark mode" aria-pressed="false" hidden>◐</button>
      </div>
    </nav>
  </header>
  <main>
      {content}
  </main>

  <footer class="site-footer">
    <div>© 2026</div>
  </footer>
  <script>
    const themeToggle = document.querySelector('.theme-toggle');
    const pageRoot = document.documentElement;
    const systemTheme = matchMedia('(prefers-color-scheme: dark)');
    const isDark = () => pageRoot.dataset.theme ? pageRoot.dataset.theme === 'dark' : systemTheme.matches;
    const syncThemeToggle = () => themeToggle.setAttribute('aria-pressed', String(isDark()));
    themeToggle.addEventListener('click', () => {{
      pageRoot.dataset.theme = isDark() ? 'light' : 'dark';
      syncThemeToggle();
      try {{ localStorage.setItem('theme', pageRoot.dataset.theme); }} catch {{}}
    }});
    systemTheme.addEventListener('change', syncThemeToggle);
    syncThemeToggle();
    themeToggle.hidden = false;
  </script>

</body>
</html>
"#,
        title_tag = title_tag,
        description = DESCRIPTION,
        url = URL,
        path = p.path,
        site_title = TITLE,
        mathjax = mathjax,
        body_class = body_class,
        home = home,
        nav = nav,
        content = p.content,
    )
}

pub fn home_wrap(body_html: &str) -> String {
    format!("<div class=\"home\">\n{}</div>\n", body_html)
}

pub fn attractors() -> String {
    let mut html = String::from("<div class=\"attractor-panel\" aria-label=\"Halvorsen chaotic attractor\">\n<div class=\"attractor-row\">\n");
    for (slug, name) in [
        ("halvorsen", "Halvorsen"),
        // ("lorenz", "Lorenz"),
        // ("aizawa", "Aizawa"),
        // ("chen-celikovsky", "Chen–Celikovsky"),
        // ("double-scroll", "Chua double-scroll"),
    ] {
        html.push_str(&format!(r#"<figure class="attractor">
  <div class="attractor-stage">
    <img src="/assets/graphics/{slug}.svg" width="240" height="210" alt="Thin trajectories of the {name} attractor">
    <canvas width="240" height="210" role="img" aria-label="Trajectories of the {name} attractor, gradually slowing to a trickle" hidden></canvas>
  </div>
</figure>
"#));
    }
    html.push_str("</div>\n</div>\n<script src=\"/assets/js/attractors.js\"></script>");
    html
}

pub fn essay_article(title: &str, date_long: &str, date_iso: &str, body_html: &str) -> String {
    format!(
        r#"<article class="essay">
  <header class="essay-header">
    <h1 class="essay-title">{title}</h1>
    <time class="essay-date" datetime="{date_iso}">{date_long}</time>
  </header>

  {toc}

  <div class="essay-body">
{body}
  </div>

  <p class="essay-back"><a href="/essays/">All essays</a></p>
</article>"#,
        title = title,
        date_iso = date_iso,
        date_long = date_long,
        body = body_html,
        toc = ESSAY_TOC,
    )
}

pub fn writeup_article(title: &str, date_long: &str, date_iso: &str, body_html: &str) -> String {
    format!(
        r#"<article class="essay">
  <header class="essay-header">
    <h1 class="essay-title">{title}</h1>
    <time class="essay-date" datetime="{date_iso}">{date_long}</time>
  </header>

  <div class="essay-body">
{body}
  </div>

  <p class="essay-back"><a href="/">Back to reading</a></p>
</article>"#,
        title = title,
        date_iso = date_iso,
        date_long = date_long,
        body = body_html,
    )
}

pub fn project_card(
    title: &str,
    affil: &str,
    desc: &str,
    link: &Option<String>,
    link_text: &str,
) -> String {
    let summary = match title.split_once(" · ") {
        Some((name, date)) => format!("{name} <small>{date}</small>"),
        None => title.to_owned(),
    };
    let link_html = match link {
        Some(l) => format!(
            "<p><a href=\"{}\">{}</a></p>",
            l, link_text
        ),
        None => String::new(),
    };
    format!(
        r#"<details class="proj">
  <summary>{summary}<span class="affil">{affil}</span></summary>
  <div class="proj-body">
    <p>{desc}</p>
    {link}
  </div>
</details>"#,
        summary = summary,
        affil = affil,
        desc = desc,
        link = link_html,
    )
}
