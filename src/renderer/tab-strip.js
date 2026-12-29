const MIDDLE_BUTTON = 1;

function createTabElement(tab, { selected, onSelect, onClose }) {
  const element = document.createElement('div');
  element.className = 'tab';
  element.role = 'tab';
  element.ariaSelected = String(selected);
  element.title = tab.title;

  const title = document.createElement('span');
  title.className = 'tab-title';
  title.textContent = tab.title;

  const close = document.createElement('button');
  close.className = 'tab-close';
  close.ariaLabel = 'Close tab';
  close.tabIndex = -1;
  close.textContent = '\uE8BB';
  close.addEventListener('click', (event) => {
    event.stopPropagation();
    onClose(tab);
  });

  element.addEventListener('click', () => onSelect(tab));
  element.addEventListener('auxclick', (event) => {
    if (event.button === MIDDLE_BUTTON) onClose(tab);
  });
  element.append(title, close);
  return element;
}

export function renderTabStrip(container, { items, active }, handlers) {
  container.replaceChildren(
    ...items.map((tab) => createTabElement(tab, { selected: tab === active, ...handlers })),
  );
}
