import type { Metadata } from 'next';

import '../globals.css';

import Sidebar from '@/components/sidebar';

export const metadata: Metadata = {
  title: 'Bowling Tracker',
  description: 'Tracking app for bowling games and scores',
};

export default function RootLayout({ children }: LayoutProps<'/'>) {
  return (
    <html lang="en" className="antialiased">
      <body className="flex flex-row">
        <Sidebar />

        <main id="main-content" className="min-w-0 flex-1">
          {children}
        </main>
      </body>
    </html>
  );
}
