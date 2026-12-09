import type { Metadata } from "next";
import { Manrope, Unbounded } from "next/font/google";
import "./globals.css";

const body = Manrope({ subsets: ["latin", "cyrillic"], variable: "--font-body", display: "swap" });
const display = Unbounded({ subsets: ["latin", "cyrillic"], variable: "--font-display", display: "swap" });

export const metadata: Metadata = {
  title: {
    default: "OneGlass — подсчёт частиц в пробах воды",
    template: "%s — OneGlass",
  },
  description:
    "OneGlass с нейросетью RT-DETR находит и считает частицы на снимках пробы воды под микроскопом в трёх спектрах света. Работает в браузере и на Windows.",
};

export default function RootLayout({ children }: Readonly<{ children: React.ReactNode }>) {
  return (
    <html lang="ru" className={`${body.variable} ${display.variable}`}>
      <body>{children}</body>
    </html>
  );
}
