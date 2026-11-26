import { Component, type ReactNode } from "react";
import { currentLang, translate } from "../lib/i18n.ts";

// One overlay throwing must never unmount the whole shell (0.4.0 blanked the window
// when the catalog crashed). The guard swaps the broken part for a small notice and
// resets itself when `resetKey` changes (e.g. the overlay is closed or switched).
type Props = { name: string; resetKey?: string | null; onClose?: () => void; children: ReactNode };
type State = { error: string | null; key?: string | null };

export class Guard extends Component<Props, State> {
  state: State = { error: null, key: this.props.resetKey };
  static getDerivedStateFromProps(props: Props, state: State): Partial<State> | null {
    if (props.resetKey !== state.key) return { error: null, key: props.resetKey };
    return null;
  }
  static getDerivedStateFromError(error: unknown): Partial<State> {
    return { error: String((error as Error)?.message ?? error) };
  }
  componentDidCatch(error: unknown) {
    console.error(`[chatnest] ${this.props.name} crashed`, error);
    (window as unknown as { __chatnestUiErrors?: string[] }).__chatnestUiErrors ??= [];
    (window as unknown as { __chatnestUiErrors: string[] }).__chatnestUiErrors.push(`${this.props.name}: ${String((error as Error)?.message ?? error)}`);
  }
  render() {
    if (!this.state.error) return this.props.children;
    if (!this.props.onClose) return null;
    return (
      <div className="scrim" onMouseDown={this.props.onClose}>
        <section className="dialog guard" role="alertdialog" data-ui-error={this.props.name}>
          <h2>{translate(currentLang(), "errorTitle")}</h2>
          <p className="muted">{this.state.error}</p>
          <div className="row">
            <button type="button" className="primary" onClick={this.props.onClose}>
              {translate(currentLang(), "errorClose")}
            </button>
          </div>
        </section>
      </div>
    );
  }
}
