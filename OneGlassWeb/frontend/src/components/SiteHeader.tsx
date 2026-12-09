"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";
import { DownloadIcon } from "./Icons";
import Logo from "./Logo";

const LINKS = [
  { href: "/", label: "О проекте" },
  { href: "/app", label: "Программа" },
];

/** Шапка сайта: логотип, разделы и кнопка скачивания MSI. */
export default function SiteHeader() {
  const pathname = usePathname();
  return (
    <header className="site-header">
      <div className="site-header-inner">
        <Link href="/" className="brand">
          <Logo />
          OneGlass
        </Link>
        <nav className="site-nav" aria-label="Разделы сайта">
          {LINKS.map((l) => (
            <Link key={l.href} href={l.href} aria-current={pathname === l.href ? "page" : undefined}>
              {l.label}
            </Link>
          ))}
        </nav>
        {/* Обычная ссылка, не <Link>: это файл, а не страница. */}
        <a className="download-btn" href="/download" download aria-label="Скачать MSI для Windows">
          <DownloadIcon size={16} />
          <span className="download-label">Скачать MSI</span>
        </a>
      </div>
    </header>
  );
}
