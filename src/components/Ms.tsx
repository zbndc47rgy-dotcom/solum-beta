import { invoke, isTauri } from "@tauri-apps/api/core";
import { useState } from "react";

type Code = { userCode: string; verificationUri: string; deviceCode: string; interval: number };

export function MsAccount() {
  const [clientId, setClientId] = useState(() => localStorage.getItem("solum-ms-client") || "");
  const [status, setStatus] = useState("");
  const [busy, setBusy] = useState(false);

  async function login() {
    setBusy(true);
    try {
      const id = clientId.trim();
      localStorage.setItem("solum-ms-client", id);
      const code = await invoke<Code>("ms_start", { clientId: id });
      setStatus(`Откройте ${code.verificationUri} и введите код ${code.userCode}`);
      const name = await invoke<string>("ms_finish", { clientId: id, deviceCode: code.deviceCode, interval: code.interval });
      setStatus(`Вы вошли как ${name}. Вход действует до закрытия SOLUM.`);
    } catch (e) { setStatus(String(e)); }
    setBusy(false);
  }

  return <>
    <div className="setting-row"><strong>Аккаунт Microsoft</strong>
      <input className="setting-input" aria-label="Client ID из Azure" placeholder="Client ID из Azure" value={clientId} onChange={(e) => setClientId(e.target.value)} />
      <button className="outline-button" disabled={busy || !isTauri()} onClick={login}>Войти</button>
    </div>
    {status && <div className="runtime-message" role="status" style={{ userSelect: "text" }}>{status}</div>}
  </>;
}
