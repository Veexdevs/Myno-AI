import { Menu, SlidersHorizontal, Plus, Mic, ArrowUp } from 'lucide-react';
import Logo from './Logo';

export default function App() {
  return (
    <div className="stage">
      <div className="screen" role="application" aria-label="Myno AI">
        {/* Top bar */}
        <div className="top-bar">
          <button className="icon-circle icon-circle--left" aria-label="Abrir menu">
            <Menu className="icon-menu" strokeWidth={2} />
          </button>
          <button className="icon-circle icon-circle--right" aria-label="Ajustes">
            <SlidersHorizontal className="icon-sliders" strokeWidth={2} />
          </button>
        </div>

        {/* Hero */}
        <div className="hero">
          <Logo />
          <h1 className="brand">
            <span className="brand__name">Nymo</span>{' '}
            <span className="brand__suffix">AI</span>
          </h1>
        </div>

        {/* Bottom input bar */}
        <div className="input-bar" role="form" aria-label="Fazer uma pergunta">
          <button className="plus-circle" aria-label="Adicionar">
            <Plus className="icon-plus" strokeWidth={4} />
          </button>
          <input
            className="query-input"
            type="text"
            placeholder="Fazer uma pergunta"
            aria-label="Fazer uma pergunta"
            autoComplete="off"
            spellCheck={false}
          />
          <button className="mic-circle" aria-label="Áudio">
            <Mic className="icon-mic" strokeWidth={2.2} />
          </button>
          <button className="send-circle" aria-label="Enviar">
            <ArrowUp className="icon-send" strokeWidth={3.5} />
          </button>
        </div>
      </div>
    </div>
  );
}
