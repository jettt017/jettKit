import { Component, type ErrorInfo, type ReactNode } from "react";
import { ViewLoadError } from "./DelayedSkeleton";

interface Props {
  resetKey: string;
  children: ReactNode;
}

interface State {
  hasError: boolean;
}

export class ViewErrorBoundary extends Component<Props, State> {
  state: State = { hasError: false };

  static getDerivedStateFromError(): State {
    return { hasError: true };
  }

  componentDidCatch(_error: Error, _info: ErrorInfo) {
    // Kept local; recovery UI offers retry without disturbing queue state
  }

  componentDidUpdate(prevProps: Props) {
    if (prevProps.resetKey !== this.props.resetKey && this.state.hasError) {
      this.setState({ hasError: false });
    }
  }

  render() {
    if (this.state.hasError) {
      return (
        <ViewLoadError
          onRetry={() => this.setState({ hasError: false })}
        />
      );
    }
    return this.props.children;
  }
}
