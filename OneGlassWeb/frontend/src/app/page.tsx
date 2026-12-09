import Link from "next/link";
import type { CSSProperties, ReactNode } from "react";
import {
  ArrowRightIcon,
  CheckIcon,
  CrossIcon,
  DownloadIcon,
  GlobeIcon,
  ImageIcon,
  LayersIcon,
  MonitorIcon,
  ScanIcon,
  ShieldIcon,
  SlidersIcon,
  TextIcon,
} from "@/components/Icons";
import Logo from "@/components/Logo";
import SiteHeader from "@/components/SiteHeader";
import { formatSize, latestInstaller } from "@/lib/downloads";
import s from "./page.module.css";

// Версия и размер установщика читаются при каждом запросе: новый MSI появляется без пересборки.
export const dynamic = "force-dynamic";

const UV = "#a78bfa";
const GREEN = "#4ade80";
const RED = "#f87171";

const STEPS: { color: string; title: string; text: string }[] = [
  {
    color: UV,
    title: "Снимите пробу",
    text: "Сфотографируйте пробу под микроскопом в трёх спектрах света: ультрафиолетовом, зелёном и красном.",
  },
  {
    color: GREEN,
    title: "Загрузите снимки",
    text: "В браузере или в программе для Windows. Нейросеть RT-DETR проверяет каждый снимок отдельно.",
  },
  {
    color: RED,
    title: "Получите результат",
    text: "Рамки вокруг частиц, таблица объектов, сводка по спектрам и описание обычным текстом.",
  },
];

const FEATURES: { icon: ReactNode; title: string; text: string }[] = [
  {
    icon: <LayersIcon />,
    title: "Три спектра света",
    text: "Разные частицы видны в разном свете. OneGlass разбирает все три снимка и считает итог по каждому.",
  },
  {
    icon: <ScanIcon />,
    title: "Рамки на снимке",
    text: "Каждый найденный объект обведён и подписан: класс и уверенность модели в процентах.",
  },
  {
    icon: <SlidersIcon />,
    title: "Порог уверенности",
    text: "Ползунок от 5 до 95 % отсекает сомнительные находки. Таблица и описание пересчитываются сразу.",
  },
  {
    icon: <TextIcon />,
    title: "Описание текстом",
    text: "Сколько объектов, в каком спектре, какая уверенность. Если результат слабый, OneGlass предупредит.",
  },
  {
    icon: <ImageIcon />,
    title: "Снимки с микроскопа",
    text: "PNG, JPEG, BMP и TIFF открываются как есть, без конвертации.",
  },
  {
    icon: <CheckIcon />,
    title: "Одинаковый результат",
    text: "Сайт и программа для Windows используют одну модель RT-DETR и один код анализа.",
  },
];

const AUDIENCE = ["Вузы", "Лаборатории", "Школы", "Компании"];

export default async function Home() {
  const msi = await latestInstaller();

  return (
    <div className={s.page}>
      <SiteHeader />

      <main>
        {/* ---------- первый экран ---------- */}
        <section className={`${s.container} ${s.hero}`}>
          <div>
            <span className={s.eyebrow}>
              <span className={s.spectrumDots} aria-hidden="true">
                <i style={{ background: UV }} />
                <i style={{ background: GREEN }} />
                <i style={{ background: RED }} />
              </span>
              Анализ проб воды
            </span>
            <h1 className={s.h1}>Находит и считает частицы в пробе воды</h1>
            <p className={s.lead}>
              Загрузите три снимка пробы под микроскопом: в ультрафиолетовом, зелёном и красном свете. Нейросеть{" "}
              <span className={s.nowrap}>RT-DETR</span> отметит каждую частицу, а OneGlass посчитает их и опишет результат обычным текстом.
            </p>
            <div className={s.actions}>
              <Link href="/app?demo" className={s.btnPrimary}>
                Попробовать на примере
                <ArrowRightIcon size={18} />
              </Link>
              <a href="#download" className={s.btnSecondary}>
                <DownloadIcon size={18} />
                Скачать для Windows
              </a>
            </div>
            <p className={s.meta}>Подписка для вузов, лабораторий, школ и компаний · В браузере и на Windows</p>
          </div>

          <figure className={s.shot}>
            <div className={s.shotBar} aria-hidden="true">
              <span className={s.dots}>
                <i />
                <i />
                <i />
              </span>
              <span className={s.tab}>Ультрафиолет (11)</span>
              <span className={`${s.tab} ${s.tabActive}`}>Зелёный (27)</span>
              <span className={s.tab}>Красный (14)</span>
            </div>
            {/* eslint-disable-next-line @next/next/no-img-element -- статичная картинка, оптимизация не нужна */}
            <img
              src="/sample.jpg"
              width={1200}
              height={835}
              alt="Снимок пробы воды в зелёном свете, найденные частицы обведены рамками с подписью уверенности"
            />
            <figcaption>Пример пробы из программы: зелёный спектр, 27 объектов при пороге 50 %</figcaption>
          </figure>
        </section>

        <div className={s.container}>
          <dl className={s.stats}>
            <div>
              <dt>3 спектра</dt>
              <dd>ультрафиолет, зелёный, красный</dd>
            </div>
            <div>
              <dt>5–95 %</dt>
              <dd>порог уверенности модели</dd>
            </div>
            <div>
              <dt>Секунды</dt>
              <dd>на анализ одной пробы</dd>
            </div>
          </dl>
        </div>

        {/* ---------- зачем ---------- */}
        <section className={`${s.section}`} id="about">
          <div className={`${s.container} ${s.split}`}>
            <div>
              <span className={s.kicker}>Зачем это нужно</span>
              <h2 className={s.h2}>Сейчас частицы в пробе считают вручную</h2>
              <p className={s.sub}>
                На очистных сооружениях и в лабораториях пробу воды смотрят под микроскопом, и лаборант
                пересчитывает частицы сам. Это долго, и результат зависит от того, кто считает.
              </p>
              <p className={s.sub}>
                OneGlass делает подсчёт автоматическим и одинаковым для каждой пробы. По нему видно, насколько
                хорошо очистка убирает частицы из воды.
              </p>
              <ul className={s.chips} aria-label="Для кого">
                {AUDIENCE.map((a) => (
                  <li key={a}>{a}</li>
                ))}
              </ul>
            </div>

            <div className={s.compare}>
              <div className={s.card}>
                <h3 className={s.h3}>Вручную</h3>
                <ul className={s.list}>
                  {[
                    "Лаборант считает частицы глазами",
                    "Долго и утомительно",
                    "Результат зависит от человека",
                    "Пробы трудно сравнивать",
                  ].map((t) => (
                    <li key={t}>
                      <span className={s.no}>
                        <CrossIcon size={16} />
                      </span>
                      {t}
                    </li>
                  ))}
                </ul>
              </div>
              <div className={`${s.card} ${s.cardAccent}`}>
                <h3 className={s.h3}>С OneGlass</h3>
                <ul className={s.list}>
                  {[
                    "Нейросеть RT-DETR отмечает каждую частицу",
                    "Результат за секунды",
                    "Одни правила для каждой пробы",
                    "Таблица и описание готовы для отчёта",
                  ].map((t) => (
                    <li key={t}>
                      <span className={s.yes}>
                        <CheckIcon size={16} />
                      </span>
                      {t}
                    </li>
                  ))}
                </ul>
              </div>
            </div>
          </div>
        </section>

        {/* ---------- как работает ---------- */}
        <section className={`${s.section} ${s.sectionAlt}`} id="how">
          <div className={s.container}>
            <span className={s.kicker}>Как это работает</span>
            <h2 className={s.h2}>Три шага от снимка до отчёта</h2>
            <ol className={s.steps}>
              {STEPS.map((step, i) => (
                <li key={step.title} className={s.card} style={{ "--c": step.color } as CSSProperties}>
                  <span className={s.stepNum}>{i + 1}</span>
                  <h3 className={s.h3}>{step.title}</h3>
                  <p>{step.text}</p>
                </li>
              ))}
            </ol>
          </div>
        </section>

        {/* ---------- возможности ---------- */}
        <section className={s.section} id="features">
          <div className={s.container}>
            <span className={s.kicker}>Возможности</span>
            <h2 className={s.h2}>Всё, что нужно для разбора пробы</h2>
            <div className={s.features}>
              {FEATURES.map((f) => (
                <div key={f.title} className={s.feature}>
                  <span className={s.featureIcon}>{f.icon}</span>
                  <h3 className={s.h3}>{f.title}</h3>
                  <p>{f.text}</p>
                </div>
              ))}
            </div>
          </div>
        </section>

        {/* ---------- две версии и скачивание ---------- */}
        <section className={`${s.section} ${s.sectionAlt}`} id="download">
          <div className={s.container}>
            <span className={s.kicker}>Две версии</span>
            <h2 className={s.h2}>В браузере или на своём компьютере</h2>

            <div className={s.versions}>
              <div className={s.card}>
                <span className={s.featureIcon}>
                  <GlobeIcon />
                </span>
                <h3 className={s.h3}>В браузере</h3>
                <p>
                  Ничего не нужно устанавливать. Снимки обрабатываются на сервере OneGlass и нигде не
                  сохраняются.
                </p>
                <Link href="/app" className={s.btnSecondary}>
                  Открыть программу
                  <ArrowRightIcon size={18} />
                </Link>
              </div>

              <div className={`${s.card} ${s.cardAccent}`}>
                <span className={s.featureIcon}>
                  <MonitorIcon />
                </span>
                <h3 className={s.h3}>Для Windows</h3>
                <p>
                  Работает без интернета: модель встроена в программу. Если есть видеокарта, анализ идёт на ней
                  через DirectML.
                </p>
                {msi ? (
                  <>
                    <a href="/download" download className={s.btnPrimary}>
                      <DownloadIcon size={18} />
                      Скачать MSI
                    </a>
                    <p className={s.fileMeta}>
                      Версия {msi.version} · {formatSize(msi.size)} · Windows 10 или 11, 64-бит
                    </p>
                  </>
                ) : (
                  <>
                    <span className={`${s.btnPrimary} ${s.btnDisabled}`} aria-disabled="true">
                      <DownloadIcon size={18} />
                      Скоро
                    </span>
                    <p className={s.fileMeta}>Установщик пока не загружен на сайт.</p>
                  </>
                )}
              </div>
            </div>

            <div className={s.license}>
              <span className={s.licenseIcon}>
                <ShieldIcon />
              </span>
              <p>
                <strong>Подписка для организаций (B2B SaaS).</strong> Вузы, лаборатории, школы и компании
                оформляют подписку и работают с OneGlass в браузере и в программе для Windows. Новые версии модели
                входят в подписку.
              </p>
            </div>
          </div>
        </section>
      </main>

      <footer className={s.footer}>
        <div className={`${s.container} ${s.footerInner}`}>
          <span className={s.footerBrand}>
            <Logo size={22} />
            OneGlass
          </span>
          <span>Анализ микрофотографий проб воды · 2026</span>
          <nav className={s.footerNav} aria-label="Ссылки в подвале">
            <Link href="/app">Программа</Link>
            <a href="/download" download>
              Скачать MSI
            </a>
          </nav>
        </div>
      </footer>
    </div>
  );
}
