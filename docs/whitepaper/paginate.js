/* Derived-artifact layout only: original financial prose stays in Markdown. */
(async () => {
  await document.fonts.ready;
  const source = document.getElementById("source");
  const pages = document.getElementById("pages");
  const nodes = Array.from(source.children);
  const masthead = document.createElement("header");
  masthead.className = "masthead";
  while (nodes.length && !/^H[2-6]$/.test(nodes[0].tagName)) masthead.append(nodes.shift());
  const title = masthead.querySelector("h1")?.textContent || document.title;
  let page, columns, columnIndex = 0;
  let pageCount = 0;
  function nextPage() {
    page = document.createElement("section");
    page.className = "paper-page";
    pageCount += 1;
    if (pageCount === 1) page.append(masthead);
    else {
      const header = document.createElement("header");
      header.className = "running-header";
      const left = document.createElement("span"), right = document.createElement("span");
      left.textContent = title;
      right.textContent = "Protocol whitepaper";
      header.append(left, right);
      page.append(header);
    }
    const body = document.createElement("div");
    body.className = "paper-body";
    columns = [document.createElement("div"), document.createElement("div")];
    columns.forEach((column) => { column.className = "paper-column"; body.append(column); });
    const footer = document.createElement("footer");
    footer.className = "paper-footer";
    footer.textContent = String(pageCount);
    page.append(body, footer);
    pages.append(page);
    columnIndex = 0;
  }
  function column() { return columns[columnIndex]; }
  function nextColumn() { if (columnIndex === 0) columnIndex = 1; else nextPage(); }
  function fits() { return column().scrollHeight <= column().clientHeight; }
  function usedHeight() {
    const last = column().lastElementChild;
    if (!last) return 0;
    return last.getBoundingClientRect().bottom - column().getBoundingClientRect().top;
  }
  function trailingHeadings() {
    const headings = [];
    while (column().lastElementChild && /^H[2-6]$/.test(column().lastElementChild.tagName)) {
      const heading = column().lastElementChild;
      heading.remove();
      headings.unshift(heading);
    }
    return headings;
  }
  function boundary(node, offset) {
    const walker = document.createTreeWalker(node, NodeFilter.SHOW_TEXT);
    let textNode, last;
    while ((textNode = walker.nextNode())) {
      last = textNode;
      if (offset <= textNode.textContent.length) return [textNode, offset];
      offset -= textNode.textContent.length;
    }
    return last ? [last, last.textContent.length] : [node, 0];
  }
  function slice(node, start, end) {
    const copy = node.cloneNode(false);
    const range = document.createRange();
    const [startNode, startOffset] = boundary(node, start);
    const [endNode, endOffset] = boundary(node, end);
    range.setStart(startNode, startOffset);
    range.setEnd(endNode, endOffset);
    copy.append(range.cloneContents());
    return copy;
  }
  function splitParagraph(node) {
    const text = node.textContent;
    const words = Array.from(text.matchAll(/\S+\s*/g), (match) => match.index + match[0].length);
    if (words.length < 20) return false;
    let low = 6, high = words.length - 6, best = 0;
    while (low <= high) {
      const middle = Math.floor((low + high) / 2);
      const candidate = slice(node, 0, words[middle - 1]);
      column().append(candidate);
      const okay = fits();
      candidate.remove();
      if (okay) { best = middle; low = middle + 1; }
      else high = middle - 1;
    }
    if (!best) return false;
    column().append(slice(node, 0, words[best - 1]));
    const remainder = slice(node, words[best - 1], text.length);
    nextColumn();
    place(remainder);
    return true;
  }
  function splitList(node) {
    const items = Array.from(node.children, (item) => item.cloneNode(true));
    if (items.length < 2) return false;
    const first = node.cloneNode(false);
    column().append(first);
    let count = 0;
    while (items.length) {
      const item = items.shift();
      first.append(item);
      if (!fits()) { item.remove(); items.unshift(item); break; }
      count += 1;
    }
    if (!count) { first.remove(); return false; }
    if (items.length) {
      const rest = node.cloneNode(false);
      if (node.tagName === "OL") rest.start = (node.start || 1) + count;
      rest.append(...items);
      nextColumn();
      place(rest);
    }
    return true;
  }
  function splitTable(node) {
    const rows = Array.from(node.querySelectorAll("tbody > tr"), (row) => row.cloneNode(true));
    if (rows.length < 2) return false;
    const first = node.cloneNode(true);
    const body = first.querySelector("tbody");
    body.replaceChildren();
    column().append(first);
    let count = 0;
    while (rows.length) {
      const row = rows.shift();
      body.append(row);
      if (!fits()) { row.remove(); rows.unshift(row); break; }
      count += 1;
    }
    if (!count) { first.remove(); return false; }
    if (rows.length) {
      const rest = node.cloneNode(true);
      rest.querySelector("tbody").replaceChildren(...rows);
      rest.querySelector("thead")?.setAttribute("data-repeated-header", "true");
      nextColumn();
      place(rest);
    }
    return true;
  }
  function place(node) {
    column().append(node);
    if (fits()) return;
    const nodeHeight = node.getBoundingClientRect().height;
    node.remove();
    if (node.tagName === "P" && splitParagraph(node)) return;
    if (/^(OL|UL)$/.test(node.tagName) && splitList(node)) return;
    const last = column().lastElementChild;
    const headingHeight = last && /^H[2-6]$/.test(last.tagName) ? last.getBoundingClientRect().height + 20 : 0;
    if (node.tagName === "TABLE" && nodeHeight < column().clientHeight - headingHeight && column().children.length) {
      const headings = trailingHeadings();
      nextColumn();
      column().append(...headings);
      place(node);
      return;
    }
    if (node.tagName === "TABLE" && splitTable(node)) return;
    if (column().children.length) {
      const previous = column().lastElementChild;
      if (column().children.length === 1 && previous && /^H[2-6]$/.test(previous.tagName)) {
        column().append(node);
        node.dataset.layoutOverflow = "true";
        return;
      }
      if (previous && /^H[2-6]$/.test(previous.tagName)) {
        const headings = trailingHeadings();
        nextColumn();
        column().append(...headings);
      } else nextColumn();
      place(node);
      return;
    }
    // A single oversized indivisible block should remain visibly marked.
    column().append(node);
    node.dataset.layoutOverflow = "true";
  }
  nextPage();
  while (nodes.length) {
    const node = nodes.shift();
    if (/^H[2-6]$/.test(node.tagName)) {
      column().append(node);
      const next = nodes[0];
      if (next) {
        // Keep successive headings and at least three text lines together.
        const remaining = column().clientHeight - usedHeight();
        const minimum = /^H[2-6]$/.test(next.tagName) ? 105 : 50;
        if (remaining < minimum && column().children.length > 1) {
          const headings = trailingHeadings();
          nextColumn();
          column().append(...headings);
        }
      }
    } else place(node);
  }
  source.remove();
  document.documentElement.dataset.pageCount = String(pageCount);
  document.documentElement.dataset.layoutOverflow = String(document.querySelectorAll("[data-layout-overflow]").length);
  document.documentElement.dataset.rendered = "true";
})();
