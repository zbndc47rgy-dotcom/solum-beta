import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";

type Account = { username: string; uuid: string };

export function ElyAccount() {
  const [account, setAccount] = useState<Account | null>(null);
  const [clientId, setClientId] = useState("");
  const [clientSecret, setClientSecret] = useState("");
  const [status, setStatus] = useState("");

  useEffect(() => {
    if (isTauri()) invoke<Account | null>("ely_account").then(setAccount).catch((e) => setStatus(String(e)));
  }, []);

  async function login() {
    setStatus("Завершите вход в браузере…");
    try {
      setAccount(await invoke<Account>("ely_login", { clientId: clientId.trim(), clientSecret: clientSecret.trim() }));
      setClientSecret("");
      setStatus("");
    } catch (e) { setStatus(String(e)); }
  }
  async function logout() {
    try { await invoke("ely_logout"); setAccount(null); } catch (e) { setStatus(String(e)); }
  }

  return <>
    <div className="setting-row"><strong>Аккаунт Ely.by</strong>
      {account ? <><span>{account.username}</span><button className="outline-button" onClick={logout}>Выйти</button></> : <>
        <input className="setting-input" aria-label="clientId" placeholder="clientId" value={clientId} onChange={(e) => setClientId(e.target.value)} />
        <input className="setting-input" type="password" aria-label="clientSecret" placeholder="clientSecret" value={clientSecret} onChange={(e) => setClientSecret(e.target.value)} />
        <button className="outline-button" disabled={!isTauri()} onClick={login}>Войти</button></>}
    </div>
    {status && <div className="runtime-message" role="status">{status}</div>}
  </>;
}
