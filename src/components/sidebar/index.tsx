'use client';

import Link from 'next/link';

import Button from './button';

type SidebarProps = {
  temp?: string;
};

export default function Sidebar(props: SidebarProps) {
  return (
    <div className="basis-1/5 shrink-0 flex flex-col justify-between gap-3 p-3">
      <div id="sidebar-header">
        <Link href="/">
          <div className="p-4 border rounded-md">
            <p>Bowling Tracker</p>
          </div>
        </Link>
      </div>

      <div id="sidebar-main" className="flex-1">
        <Button href="/">Test</Button>
      </div>

      <div id="sidebar-footer">
        <Button onClick={() => console.log('clicked settings')}>
          Settings
        </Button>
      </div>
    </div>
  );
}
