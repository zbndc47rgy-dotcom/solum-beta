import { invoke, isTauri } from "@tauri-apps/api/core";
import { useCallback, useEffect, useState } from "react";

type Instance = { id: string; name: string; version: string; loader: string; memoryGb: number };
type Java = { path: string; version: string; major: number };

export function InstancesPage({ memory }: { memory: number }) {
  const [items, setItems] = useState<Instance[]>([]);
  const [name, setName] = useState("");
  const [version, setVersion] = useState("");
  const [loader, setLoader] = useState("vanilla");
  const [error, setError] = useState("");
  const [busy, setBusy] = useState("");

  const run = useCallback(async (action?: () => Promise<unknown>) => {
    try {
      if (!isTauri()) throw "Сборки доступны только в приложении SOLUM, не в браузере.";
      await action?.();
      setItems(await invoke<Instance[]>("list_instances"));
      setError("");
    } catch (e) { setError(String(e)); }
  }, []);
  useEffect(() => { void run(); }, [run]);

  return <>
    <div className="page-intro"><h1>Мои сборки</h1><p>Vanilla 1.19 и новее запускается полностью после входа Microsoft, без входа — в демо-режиме. Первая загрузка может занять несколько минут.</p></div>
    <section className="settings-section">
      <div className="toolbar">
        <input className="setting-input" aria-label="Название" placeholder="Название" value={name} onChange={(e) => setName(e.target.value)} />
        <input className="setting-input" aria-label="Версия" placeholder="Версия, напр. 1.21.4" value={version} onChange={(e) => setVersion(e.target.value)} />
        <select className="setting-input" aria-label="Загрузчик" value={loader} onChange={(e) => setLoader(e.target.value)}>
          {["vanilla", "fabric", "forge", "neoforge", "quilt"].map((l) => <option key={l}>{l}</option>)}
        </select>
        <button className="primary-button" onClick={() => run(async () => { await invoke("create_instance", { name, version, loader, memoryGb: memory }); setName(""); })}>Создать сборку</button>
      </div>
      {error && <div className="runtime-message" role="alert">{error}</div>}
      {items.map((i) => <div className="setting-row" key={i.id}>
        <div><strong>{i.name}</strong><span>{i.version}, {i.loader}, {i.memoryGb} ГБ</span></div>
        <button className="primary-button" disabled={busy !== ""} onClick={async () => { setBusy(i.id); await run(() => invoke("play_instance", { id: i.id })); setBusy(""); }}>{busy === i.id ? "Скачиваем и запускаем…" : "Играть"}</button>
        <button className="outline-button" disabled={busy === i.id} onClick={() => run(() => invoke("remove_instance", { id: i.id }))}>В корзину SOLUM</button>
      </div>)}
    </section>
  </>;
}

export function JavaList() {
  const [result, setResult] = useState("");
  async function search() {
    setResult("Ищем…");
    try {
      const list = await invoke<Java[]>("detect_java");
      setResult(list.map((j) => `Java ${j.major} (${j.version}): ${j.path}`).join("\n") || "Java не найдена.");
    } catch (e) { setResult(`Не удалось проверить Java: ${String(e)}`); }
  }
  return <><div className="setting-row"><strong>Установленная Java</strong><button className="outline-button" disabled={!isTauri()} onClick={search}>Найти Java</button></div>
    {result && <div className="runtime-message" style={{ whiteSpace: "pre-wrap" }}>{result}</div>}</>;
}
