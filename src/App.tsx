import { Component, type ErrorInfo, type ReactNode } from "react";
import DrillApp from "@chimera/drill";

/**
 * The app shell.
 *
 * The drill is the whole screen: the vendored tree carries the design system, so the shell adds
 * nothing to it but the boundary that keeps a failure from being a blank page.
 */
class Boundary extends Component<{ children: ReactNode }, { message: string | null }> {
  state: { message: string | null } = { message: null };

  static getDerivedStateFromError(error: unknown): { message: string } {
    return { message: error instanceof Error ? error.message : String(error) };
  }

  componentDidCatch(error: Error, info: ErrorInfo): void {
    console.error("the drill failed:", error, info);
  }

  render(): ReactNode {
    if (this.state.message !== null) {
      return (
        <div className="shell-error">
          <h1>Phoneme Coach</h1>
          <p>The drill could not start.</p>
          <pre>{this.state.message}</pre>
        </div>
      );
    }
    return this.props.children;
  }
}

export default function App() {
  return (
    <Boundary>
      <DrillApp />
    </Boundary>
  );
}
