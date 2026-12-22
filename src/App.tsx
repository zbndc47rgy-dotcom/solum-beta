import { useEffect, useMemo, useState } from "react";
import {
  Activity, ArrowDownToLine, Blocks, BookOpen, Check, ChevronDown, CloudDownload, Cpu, Gamepad2, Layers3, Leaf, Library, Moon, Settings,
  ShieldCheck, SlidersHorizontal, Sparkles, Sun, Terminal, X,
} from "lucide-react";
import { InstancesPage, JavaList } from "./components/Game";
import { ElyAccount } from "./components/Ely";
import { MsAccount } from "./components/Ms";
import { readAppInfo, readRuntimeStatus, type AppInfo } from "./lib/tauri";

type Page = "home" | "instances" | "downloads" | "settings";
type Theme = "dark" | "light";

const nav = [
  { id: "home" as const, label: "Главная", icon: Library },
  { id: "instances" as const, label: "Сборки", icon: Layers3 },
  { id: "downloads" as const, label: "Загрузки", icon: CloudDownload },
];

function App() {
  const [page, setPage] = useState<Page>("home");
  const [theme, setTheme] = useState<Theme>(() => (localStorage.getItem("solum-theme") as Theme) || "dark");
  const [nickname, setNickname] = useState(() => localStorage.getItem("solum-nickname") || "Player");
  const [memory, setMemory] = useState(() => Number(localStorage.getItem("solum-memory") || 4));
  const [appInfo, setAppInfo] = useState<AppInfo | null>(null);
  const [runtimeStatus, setRuntimeStatus] = useState("Проверяем связь с системной частью…");
  const [notice, setNotice] = useState("");
  const [showProfile, setShowProfile] = useState(false);

  useEffect(() => {
    document.documentElement.dataset.theme = theme;
    localStorage.setItem("solum-theme", theme);
  }, [theme]);

  useEffect(() => {
    readAppInfo().then(setAppInfo).catch(() => setAppInfo(null));
    readRuntimeStatus().then(setRuntimeStatus).catch(() => setRuntimeStatus("Не удалось связаться с Rust backend."));
  }, []);

  const title = useMemo(() => ({ home: "Главная", instances: "Мои сборки", downloads: "Загрузки", settings: "Настройки" })[page], [page]);
  const inform = (message: string) => {
    setNotice(message);
    window.setTimeout(() => setNotice(""), 3200);
  };

  function saveNickname(value: string) {
    setNickname(value);
    localStorage.setItem("solum-nickname", value);
  }

  function saveMemory(value: number) {
    setMemory(value);
    localStorage.setItem("solum-memory", String(value));
  }

  return (
    <div className="app-shell">
      <aside className="sidebar">
        <div className="brand-lockup">
          <div className="brand-mark"><Leaf size={22} strokeWidth={1.8} /></div>
          <div><div className="brand-name">SOLUM</div><div className="brand-caption">MINECRAFT LAUNCHER</div></div>
        </div>

        <div className="sidebar-label">РАБОЧЕЕ ПРОСТРАНСТВО</div>
        <nav className="main-nav">
          {nav.map(({ id, label, icon: Icon }) => (
            <button key={id} className={`nav-item ${page === id ? "active" : ""}`} onClick={() => setPage(id)}>
              <Icon size={18} strokeWidth={1.8} /><span>{label}</span>{id === "downloads" && <span className="nav-dot" />}
            </button>
          ))}
        </nav>

        <div className="sidebar-label library-label">БИБЛИОТЕКА</div>
        <button className="nav-item muted-nav" onClick={() => inform("Каталог модификаций появится в одном из следующих обновлений.")}><Blocks size={18} /><span>Каталог контента</span><span className="soon-tag">СКОРО</span></button>
        <button className="nav-item muted-nav" onClick={() => inform("Документация SOLUM готовится.")}><BookOpen size={18} /><span>Документация</span></button>

        <div className="sidebar-spacer" />
        <div className="sidebar-card">
          <div className="sidebar-card-icon"><ShieldCheck size={17} /></div>
          <div><strong>Без лишнего.</strong><p>Только то, что нужно.</p></div>
          <Sparkles className="sidebar-sparkle" size={15} />
        </div>
        <button className={`nav-item settings-link ${page === "settings" ? "active" : ""}`} onClick={() => setPage("settings")}><Settings size={18} /><span>Настройки</span></button>
        <div className="sidebar-footer"><span className="status-led" /> SOLUM {appInfo?.version || "0.1.0"} <span className="footer-separator">·</span> PREVIEW</div>
      </aside>

      <main className="main-area">
        <header className="topbar">
          <div className="breadcrumbs"><span>WORKSPACE</span><span className="crumb-slash">/</span><strong>{title.toUpperCase()}</strong></div>
          <div className="topbar-actions">
            <div className="system-pill"><span className="status-led" /> Система готова</div>
            <button className="icon-button theme-toggle" aria-label="Сменить тему" onClick={() => setTheme(theme === "dark" ? "light" : "dark")}>{theme === "dark" ? <Sun size={17} /> : <Moon size={17} />}</button>
            <div className="profile-wrap">
              <button className="profile-button" onClick={() => setShowProfile(!showProfile)}><div className="avatar">{nickname.slice(0, 1).toUpperCase()}</div><span>{nickname}</span><ChevronDown size={14} /></button>
              {showProfile && <div className="profile-menu"><div className="profile-menu-title">Локальный профиль</div><input value={nickname} onChange={(e) => saveNickname(e.target.value)} maxLength={16} aria-label="Имя профиля" /><p>Это имя для интерфейса. Авторизация Minecraft ещё не подключена.</p></div>}
            </div>
          </div>
        </header>

        <div className="page-content">
          {page === "home" && <HomePage onNavigate={setPage} onNotice={inform} />}
          {page === "instances" && <InstancesPage memory={memory} />}
          {page === "downloads" && <DownloadsPage />}
          {page === "settings" && <SettingsPage theme={theme} setTheme={setTheme} memory={memory} setMemory={saveMemory} nickname={nickname} setNickname={saveNickname} appInfo={appInfo} runtimeStatus={runtimeStatus} />}
        </div>
        <footer className="bottom-bar"><span><span className="status-led" /> ВСЁ СПОКОЙНО</span><span className="bottom-center">YOUR WORLD. YOUR FREEDOM.</span><span>MADE FOR PLAY <Leaf size={12} /></span></footer>
      </main>
      {notice && <div className="toast"><Check size={16} />{notice}<button onClick={() => setNotice("")} aria-label="Закрыть"><X size={14} /></button></div>}
    </div>
  );
}

function HomePage({ onNavigate, onNotice }: { onNavigate: (page: Page) => void; onNotice: (message: string) => void }) {
  return <>
    <div className="welcome-row"><div><div className="eyebrow"><span className="eyebrow-line" /> ТВОЁ ПРОСТРАНСТВО ДЛЯ ИГРЫ</div><h1>С возвращением,<br /><em>путешественник.</em></h1><p className="welcome-subtitle">Твой мир начинается здесь. Всё необходимое — в одном месте.</p></div><div className="welcome-decoration"><div className="orbit orbit-one" /><div className="orbit orbit-two" /><div className="deco-leaf"><Leaf size={72} strokeWidth={0.8} /></div><span className="deco-star star-a">✳</span><span className="deco-star star-b">✦</span></div></div>
    <section className="hero-card">
      <div className="hero-art"><div className="hero-sun" /><div className="mountain mountain-back" /><div className="mountain mountain-front" /><div className="pine pine-one">♠</div><div className="pine pine-two">♠</div><div className="hero-ground" /><div className="hero-grain" /></div>
      <div className="hero-content"><div className="hero-kicker"><span className="tiny-dot" /> ТВОЯ БИБЛИОТЕКА</div><h2>Каждый мир<br />начинается <em>с идеи.</em></h2><p>Подготовь сборку, выбери версию и отправляйся исследовать.</p><button className="primary-button" onClick={() => onNavigate("instances")}>Мои сборки <ArrowDownToLine size={16} /></button></div>
      <div className="hero-index">01 <span>/</span> 04</div>
    </section>
    <div className="section-heading"><div><div className="eyebrow small-eyebrow">БЫСТРЫЙ ДОСТУП</div><h3>Твоя мастерская</h3></div><span className="section-note">Всё под рукой</span></div>
    <div className="quick-grid">
      <button className="quick-card" onClick={() => onNavigate("instances")}><div className="quick-icon green-icon"><Layers3 size={19} /></div><div><strong>Игровые сборки</strong><p>Версии и конфигурации</p></div><span className="quick-arrow">↗</span></button>
      <button className="quick-card" onClick={() => onNavigate("downloads")}><div className="quick-icon amber-icon"><CloudDownload size={19} /></div><div><strong>Загрузки</strong><p>Файлы и обновления</p></div><span className="quick-arrow">↗</span></button>
      <button className="quick-card" onClick={() => onNotice("Каталог появится после подключения источников контента.")}><div className="quick-icon blue-icon"><Blocks size={19} /></div><div><strong>Каталог</strong><p>Моды, карты и шейдеры</p></div><span className="coming-label">СКОРО</span></button>
    </div>
    <div className="lower-grid"><section className="panel status-panel"><div className="panel-heading"><div><div className="eyebrow small-eyebrow">СОСТОЯНИЕ</div><h3>Система в порядке</h3></div><Activity size={18} className="panel-muted-icon" /></div><div className="status-row"><div className="status-symbol"><Cpu size={17} /></div><div><strong>Среда приложения</strong><p>Интерфейс и системное ядро</p></div><span className="ready-label">ГОТОВО</span></div><div className="status-row"><div className="status-symbol"><Gamepad2 size={17} /></div><div><strong>Игровое окружение</strong><p>Minecraft Core ещё не подключён</p></div><span className="pending-label">ОЖИДАНИЕ</span></div></section>
      <section className="panel philosophy-panel"><div className="philosophy-mark"><Leaf size={20} /></div><div className="eyebrow small-eyebrow">ФИЛОСОФИЯ SOLUM</div><h3>Меньше шума.<br /><em>Больше свободы.</em></h3><p>Без рекламы, лишних процессов и платных преимуществ. Только лаунчер, который помогает играть.</p><div className="philosophy-line" /></section></div>
  </>;
}

function DownloadsPage() {
  return <><div className="page-intro"><div className="eyebrow"><span className="eyebrow-line" /> ЦЕНТР ЗАГРУЗОК</div><h1>Всё под <em>контролем.</em></h1><p>Загрузки, обновления и история операций.</p></div><div className="empty-state download-empty"><div className="empty-illustration"><div className="empty-circle"><CloudDownload size={32} /></div><span className="empty-spark spark-one">✦</span><span className="empty-spark spark-two">✳</span></div><h2>Пока ничего не загружается.</h2><p>Когда появятся загрузки Minecraft, модов или обновлений, ты увидишь их здесь.</p><div className="download-feature-row"><div><PauseIcon /><strong>Пауза и продолжение</strong><span>Не начинай заново после обрыва</span></div><div><ShieldCheck size={18} /><strong>Проверка файлов</strong><span>Контроль целостности загрузок</span></div></div></div></>;
}

function PauseIcon() { return <div className="pause-icon"><span /><span /></div>; }

function SettingsPage({ theme, setTheme, memory, setMemory, nickname, setNickname, appInfo, runtimeStatus }: { theme: Theme; setTheme: (v: Theme) => void; memory: number; setMemory: (v: number) => void; nickname: string; setNickname: (v: string) => void; appInfo: AppInfo | null; runtimeStatus: string }) {
  return <><div className="page-intro"><div className="eyebrow"><span className="eyebrow-line" /> ПОД ТВОЙ СТИЛЬ</div><h1>Настройки <em>SOLUM.</em></h1><p>Настрой приложение и подготовь параметры будущих игровых сборок.</p></div><div className="settings-layout"><div className="settings-main"><section className="settings-section"><div className="settings-section-title"><div className="settings-section-icon"><SlidersHorizontal size={17} /></div><div><h3>Внешний вид</h3><p>Выбери атмосферу своего рабочего пространства.</p></div></div><div className="setting-row"><div><strong>Тема приложения</strong><span>Можно переключить в любой момент.</span></div><div className="theme-options"><button className={theme === "dark" ? "selected" : ""} onClick={() => setTheme("dark")}><Moon size={15} /> Тёмная</button><button className={theme === "light" ? "selected" : ""} onClick={() => setTheme("light")}><Sun size={15} /> Светлая</button></div></div></section><section className="settings-section"><div className="settings-section-title"><div className="settings-section-icon"><Gamepad2 size={17} /></div><div><h3>Игровые параметры</h3><p>Предварительные настройки для будущих запусков.</p></div></div><div className="setting-row"><div><strong>Выделение оперативной памяти</strong><span>Настройка будет применяться к Minecraft после подключения ядра.</span></div><div className="memory-control"><button onClick={() => setMemory(Math.max(2, memory - 1))}>−</button><strong>{memory} GB</strong><button onClick={() => setMemory(Math.min(16, memory + 1))}>+</button></div></div><div className="setting-row"><div><strong>Имя локального профиля</strong><span>Отображается в интерфейсе SOLUM.</span></div><input className="setting-input" value={nickname} onChange={(e) => setNickname(e.target.value.slice(0, 16))} /></div></section><section className="settings-section"><div className="settings-section-title"><div className="settings-section-icon"><Terminal size={17} /></div><div><h3>О приложении</h3><p>Текущая версия и состояние системного моста.</p></div></div><div className="about-row"><span>Версия</span><strong>{appInfo?.version || "0.1.0 · Preview"}</strong></div><div className="about-row"><span>Платформа</span><strong>{appInfo?.platform || "Определяется при запуске"}</strong></div><div className="about-row"><span>Rust backend</span><strong className="about-connected"><span className="status-led" /> {appInfo ? "Подключён" : "Ожидает Tauri"}</strong></div><div className="runtime-message">{runtimeStatus}</div><JavaList /><MsAccount /><ElyAccount /></section></div><aside className="settings-aside"><div className="settings-aside-mark"><Leaf size={25} /></div><div className="eyebrow small-eyebrow">SOLUM PROMISE</div><h3>Твои настройки.<br /><em>Твои правила.</em></h3><p>Мы не продаём функции, не показываем рекламу и не навязываем ненужные программы.</p><div className="promise-list"><span><Check size={14} /> Бесплатно</span><span><Check size={14} /> Без рекламы</span><span><Check size={14} /> Open-source</span></div></aside></div></>;
}

export default App;
