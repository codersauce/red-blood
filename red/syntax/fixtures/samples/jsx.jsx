import React, { useState } from "react";

// A component
export function List({ items, onPick }) {
  const [open, setOpen] = useState(false);
  return (
    <>
      <ul className="list" data-count={items.length} hidden>
        {items.map((item) => (
          <li key={item.id} onClick={() => onPick(item)}>
            {item.name} &amp; more
          </li>
        ))}
      </ul>
      {/* a comment */}
      {open && <Menu.Item {...items[0]} label={'x'} />}
      <button onClick={() => setOpen(!open)}>Toggle 世界</button>
    </>
  );
}

const Wrapped = (props) => <List {...props} items={[{ id: 1, name: "one" }]} />;
