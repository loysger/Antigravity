import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import {
  Shield,
  Key,
  LogIn,
  LogOut,
  Cpu,
  Zap,
  Terminal,
  Square,
  Globe,
  CheckCircle,
  RefreshCw,
} from 'lucide-react';
import pkg from '../package.json';

const DEFAULT_GATEWAY_URL =
  (import.meta as any).env?.VITE_GATEWAY_URL || 'https://api.antigravity.dev';

const dict = {
  ru: {
    subtitle: 'Десктопный клиент-лаунчер Antigravity',
    accessKey: 'Ключ доступа',
    gateway: 'Адрес шлюза',
    connect: 'Подключиться',
    connected: 'Подключено',
    logout: 'Выйти',
    proxyActive: 'Локальный шлюз активен (127.0.0.1:8047)',
    proxyStopped: 'Шлюз остановлен',
    launchTitle: 'Запуск окружения',
    launchHint: 'Выберите инструмент для подключения через локальный шлюз :8047',
    stop: 'Остановить',
    getKey: 'Получить ключ',
    support: 'Поддержка',
    releases: 'Скачать релиз',
  },
  en: {
    subtitle: 'Antigravity Desktop Launcher Client',
    accessKey: 'Access Key',
    gateway: 'Gateway URL',
    connect: 'Connect',
    connected: 'Connected',
    logout: 'Logout',
    proxyActive: 'Local Gateway Active (127.0.0.1:8047)',
    proxyStopped: 'Gateway Stopped',
    launchTitle: 'Launch Environment',
    launchHint: 'Choose a tool to route through local gateway :8047',
    stop: 'Stop',
    getKey: 'Get Key',
    support: 'Support',
    releases: 'Releases',
  },
};

export default function App() {
  const [lang, setLang] = useState<'ru' | 'en'>('ru');
  const [token, setToken] = useState('');
  const [gatewayUrl, setGatewayUrl] = useState(DEFAULT_GATEWAY_URL);
  const [connected, setConnected] = useState(false);
  const [proxyRunning, setProxyRunning] = useState(false);
  const [busy, setBusy] = useState(false);
  const [statusMsg, setStatusMsg] = useState('');
  const [error, setError] = useState('');

  const t = dict[lang];

  useEffect(() => {
    invoke<string>('get_saved_token')
      .then((saved) => {
        if (saved) {
          setToken(saved);
          setConnected(true);
        }
      })
      .catch(() => {});

    invoke<boolean>('get_proxy_status')
      .then(setProxyRunning)
      .catch(() => {});
  }, []);

  const handleConnect = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!token.trim()) return;
    setError('');
    try {
      await invoke('save_token', { token: token.trim() });
      setConnected(true);
    } catch (err: any) {
      setError(String(err));
    }
  };

  const handleLogout = async () => {
    await invoke('stop_proxy').catch(() => {});
    await invoke('clear_saved_token').catch(() => {});
    setProxyRunning(false);
    setConnected(false);
    setToken('');
    setStatusMsg('');
  };

  const handleStart = async (profile: string) => {
    setBusy(true);
    setError('');
    try {
      const msg = await invoke<string>('start_gateway', {
        token: token.trim(),
        gatewayUrl,
        profile,
      });
      setProxyRunning(true);
      setStatusMsg(msg);
    } catch (err: any) {
      setError(String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleStop = async () => {
    setBusy(true);
    setError('');
    try {
      const msg = await invoke<string>('stop_proxy');
      setProxyRunning(false);
      setStatusMsg(msg);
    } catch (err: any) {
      setError(String(err));
    } finally {
      setBusy(false);
    }
  };

  if (!connected) {
    return (
      <div className="min-h-screen bg-[#0A0A0A] flex items-center justify-center p-6 text-white font-sans relative">
        <button
          onClick={() => setLang(lang === 'ru' ? 'en' : 'ru')}
          className="absolute top-4 right-4 flex items-center gap-1.5 px-3 py-2 bg-white/5 hover:bg-white/10 border border-white/10 rounded-lg text-xs text-gray-300"
        >
          <Globe className="w-4 h-4" />
          <span>{lang.toUpperCase()}</span>
        </button>

        <div className="w-full max-w-md p-8 bg-white/5 border border-white/10 rounded-3xl shadow-2xl">
          <div className="flex flex-col items-center mb-6">
            <div className="w-14 h-14 bg-gradient-to-br from-blue-500 to-purple-600 rounded-2xl flex items-center justify-center mb-3">
              <Shield className="w-7 h-7 text-white" />
            </div>
            <h1 className="text-2xl font-bold">Antigravity Client</h1>
            <p className="text-xs text-gray-400 mt-1">
              {t.subtitle} · v{pkg.version}
            </p>
          </div>

          <form onSubmit={handleConnect} className="space-y-4">
            <div>
              <label className="block text-xs text-gray-400 mb-1.5">
                {t.accessKey}
              </label>
              <div className="relative">
                <Key className="w-4 h-4 text-gray-500 absolute left-3.5 top-3.5" />
                <input
                  type="password"
                  value={token}
                  onChange={(e) => setToken(e.target.value)}
                  placeholder="IMPULS-..."
                  className="w-full pl-10 pr-4 py-3 bg-black/40 border border-white/10 rounded-xl text-sm text-white outline-none focus:border-blue-500"
                  required
                />
              </div>
            </div>

            <div>
              <label className="block text-xs text-gray-400 mb-1.5">
                {t.gateway}
              </label>
              <input
                type="text"
                value={gatewayUrl}
                onChange={(e) => setGatewayUrl(e.target.value)}
                className="w-full px-4 py-2.5 bg-black/40 border border-white/10 rounded-xl text-xs text-gray-300 outline-none focus:border-blue-500"
              />
            </div>

            {error && (
              <div className="text-xs text-red-400 bg-red-500/10 border border-red-500/20 rounded-xl p-3">
                {error}
              </div>
            )}

            <button
              type="submit"
              className="w-full py-3 bg-gradient-to-r from-blue-600 to-purple-600 hover:from-blue-500 hover:to-purple-500 rounded-xl text-sm font-semibold flex items-center justify-center gap-2"
            >
              <LogIn className="w-4 h-4" />
              <span>{t.connect}</span>
            </button>
          </form>

          <div className="mt-6 flex items-center justify-center gap-6 text-xs text-gray-500">
            <a
              href="https://t.me/AntigravityVipbot"
              target="_blank"
              rel="noreferrer"
              className="hover:text-blue-400"
            >
              {t.getKey}
            </a>
            <a
              href="https://t.me/Ultimateadvansed"
              target="_blank"
              rel="noreferrer"
              className="hover:text-blue-400"
            >
              {t.support}
            </a>
            <a
              href="https://github.com/loysger/Antigravity/releases"
              target="_blank"
              rel="noreferrer"
              className="hover:text-blue-400"
            >
              {t.releases}
            </a>
          </div>
        </div>
      </div>
    );
  }

  return (
    <div className="min-h-screen bg-[#0A0A0A] p-6 text-white font-sans flex flex-col items-center">
      <div className="w-full max-w-3xl space-y-6">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-3">
            <div className="w-10 h-10 bg-gradient-to-br from-blue-500 to-purple-600 rounded-xl flex items-center justify-center">
              <Shield className="w-5 h-5" />
            </div>
            <div>
              <div className="flex items-center gap-2">
                <h2 className="text-lg font-bold">Antigravity Client</h2>
                <span className="text-[10px] font-mono bg-white/10 px-1.5 py-0.5 rounded">
                  v{pkg.version}
                </span>
              </div>
              <div className="text-xs text-emerald-400 flex items-center gap-1">
                <CheckCircle className="w-3 h-3" />
                <span>{t.connected}</span>
              </div>
            </div>
          </div>

          <div className="flex items-center gap-2">
            <button
              onClick={() => setLang(lang === 'ru' ? 'en' : 'ru')}
              className="px-3 py-2 bg-white/5 hover:bg-white/10 border border-white/10 rounded-lg text-xs"
            >
              {lang.toUpperCase()}
            </button>
            <button
              onClick={handleLogout}
              className="px-3 py-2 bg-white/5 hover:bg-red-500/20 border border-white/10 rounded-lg text-xs flex items-center gap-1.5"
            >
              <LogOut className="w-3.5 h-3.5" />
              <span>{t.logout}</span>
            </button>
          </div>
        </div>

        <div className="bg-white/5 border border-white/10 rounded-2xl p-5 space-y-4">
          <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
            <div>
              <h3 className="font-semibold">{t.launchTitle}</h3>
              <p className="text-xs text-gray-400 mt-0.5">{t.launchHint}</p>
              <p className="text-xs mt-2 font-mono text-emerald-400">
                {proxyRunning ? t.proxyActive : t.proxyStopped}
              </p>
            </div>

            <div className="flex flex-wrap items-center gap-2">
              <button
                onClick={() => handleStart('Antigravity IDE')}
                disabled={busy}
                className="px-3 py-2 bg-blue-500/15 hover:bg-blue-500/25 border border-blue-500/30 rounded-xl text-xs font-semibold flex items-center gap-1.5"
              >
                <Cpu className="w-3.5 h-3.5 text-blue-400" />
                <span>IDE</span>
              </button>
              <button
                onClick={() => handleStart('Antigravity 2.0')}
                disabled={busy}
                className="px-3 py-2 bg-purple-500/15 hover:bg-purple-500/25 border border-purple-500/30 rounded-xl text-xs font-semibold flex items-center gap-1.5"
              >
                <Zap className="w-3.5 h-3.5 text-purple-400" />
                <span>v2.0</span>
              </button>
              <button
                onClick={() => handleStart('Antigravity CLI')}
                disabled={busy}
                className="px-3 py-2 bg-emerald-500/15 hover:bg-emerald-500/25 border border-emerald-500/30 rounded-xl text-xs font-semibold flex items-center gap-1.5"
              >
                <Terminal className="w-3.5 h-3.5 text-emerald-400" />
                <span>CLI</span>
              </button>
              <button
                onClick={handleStop}
                disabled={busy || !proxyRunning}
                className="px-3 py-2 bg-rose-500/15 hover:bg-rose-500/25 border border-rose-500/30 rounded-xl text-xs font-semibold flex items-center gap-1.5 disabled:opacity-40"
              >
                {busy ? (
                  <RefreshCw className="w-3.5 h-3.5 animate-spin" />
                ) : (
                  <Square className="w-3.5 h-3.5 text-rose-400" />
                )}
                <span>{t.stop}</span>
              </button>
            </div>
          </div>

          {statusMsg && (
            <div className="text-xs text-gray-300 bg-black/30 border border-white/5 rounded-xl p-3 font-mono">
              {statusMsg}
            </div>
          )}

          {error && (
            <div className="text-xs text-red-400 bg-red-500/10 border border-red-500/20 rounded-xl p-3">
              {error}
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
