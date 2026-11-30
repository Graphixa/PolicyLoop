#let theme = yaml("theme.yaml")
#let page-layout(body) = {
  set page(paper: "a4", margin: 24mm,
    header: grid(columns: (1fr, 1fr), image("logo.svg", height: 8mm), align(right, text(fill: rgb(theme.accent), theme.brand))),
    footer: context align(right, counter(page).display("1")))
  set text(font: "Libertinus Serif", size: theme.body_size * 1pt)
  body
}
#let inline(block) = {
  if "runs" not in block { return block.text }
  for run in block.runs {
    let content = if run.at("code", default: false) { raw(run.text) } else { text(run.text) }
    if run.bold { content = strong(content) }
    if run.italic { content = emph(content) }
    if run.at("strike", default: false) { content = strike(content) }
    if "link" in run { content = link(run.link, underline(content)) }
    content
  }
}
#let block-image(path, alt) = block(image(path, width: 45%, alt: alt))
#let render-block(block) = {
    if block.type == "heading" {
      heading(level: block.at("level", default: 2), inline(block))
    } else if block.type == "paragraph" {
      par(inline(block))
    } else if block.type == "code" {
      raw(block.text, block: true, lang: block.language)
    } else if block.type == "image" {
      block-image(block.path, block.alt)
    } else if block.type == "table" {
      let cell(value) = if type(value) == dictionary { inline(value) } else { value }
      let alignment = (default: left, left: left, center: center, right: right)
      table(
        columns: block.headers.len(),
        inset: 6pt,
        align: block.at("alignments", default: ("default",)).map(value => alignment.at(value)),
        table.header(..block.headers.map(cell)),
        ..block.rows.flatten().map(cell),
      )
    } else if block.type == "list" {
      let checks = block.at("checks", default: ())
      let items = block.items.enumerate().map(((index, item)) => {
        let checked = checks.at(index, default: none)
        if checked == none { item.map(render-block).join() }
        else {
          par((if checked { "[x] " } else { "[ ] " }) + inline(item.first()))
          item.slice(1).map(render-block).join()
        }
      })
      if block.start == none { list(..items) }
      else { enum(start: block.start, ..items) }
    } else {
      panic("Unsupported spike node: " + block.type)
    }
}
#let render(doc) = {
  show: page-layout
  text(size: theme.heading_size * 1pt, fill: rgb(theme.accent), weight: "bold", doc.title)
  parbreak()
  for block in doc.blocks { render-block(block) }
}
