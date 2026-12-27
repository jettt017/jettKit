import { describe, expect, it, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { SecuritySection } from './SecuritySection';
import { FAQ_ITEMS } from '../data/content';
import { RELEASE_METADATA } from '../data/release';

// Mock matchMedia for jsdom
Object.defineProperty(window, 'matchMedia', {
  writable: true,
  value: vi.fn().mockImplementation((query: string) => ({
    matches: false,
    media: query,
    onchange: null,
    addListener: vi.fn(),
    removeListener: vi.fn(),
    addEventListener: vi.fn(),
    removeEventListener: vi.fn(),
    dispatchEvent: vi.fn(),
  })),
});

describe('SecuritySection & Security FAQ', () => {
  it('renders the redesigned 2-column Security section with dynamic metadata and shield.webp', () => {
    const { container } = render(<SecuritySection />);

    expect(screen.getByRole('heading', { level: 2 })).toHaveTextContent(
      /Security you can\s*verify\./
    );
    expect(
      screen.getByText(
        'Check that your installer matches the official JettKit release. Your file stays on your device.'
      )
    ).toBeInTheDocument();

    const verifyBtn = screen.getByRole('button', { name: /Verify download/i });
    expect(verifyBtn).toBeInTheDocument();

    const sourceLink = screen.getByRole('link', { name: /View source/i });
    expect(sourceLink).toHaveAttribute(
      'href',
      'https://github.com/jettt017/jettKit'
    );

    expect(
      screen.getByText(`${RELEASE_METADATA.versionTag} · Unsigned pre-release`)
    ).toBeInTheDocument();

    const img = container.querySelector('img.security-shield-img');
    expect(img).not.toBeNull();
    expect(img).toHaveAttribute('src', 'assets/illustrations/shield.webp');
    expect(img).toHaveAttribute('alt', '');
    expect(img).toHaveAttribute('width', '1254');
    expect(img).toHaveAttribute('height', '1254');
  });

  it('opens Verify your download modal from CTA and closes with Escape', async () => {
    const user = userEvent.setup();
    render(<SecuritySection />);

    const verifyBtn = screen.getByRole('button', { name: /Verify download/i });
    await user.click(verifyBtn);

    expect(
      screen.getByRole('heading', { name: 'Verify your download' })
    ).toBeInTheDocument();

    await user.keyboard('{Escape}');
    expect(document.activeElement).toBe(verifyBtn);
  });

  it('includes the 3 required security FAQ questions without bypass instructions or SignPath approval claims', () => {
    const questions = FAQ_ITEMS.map((item) => item.question);
    expect(questions).toContain('Why does Windows show a security warning?');
    expect(questions).toContain('How can I verify my download?');
    expect(questions).toContain('Is JettKit digitally signed?');

    const allAnswers = FAQ_ITEMS.map((item) => item.answer).join(' ');
    expect(allAnswers).not.toMatch(/run anyway|bypass smartscreen/i);
    expect(allAnswers).not.toMatch(/signpath/i);
  });
});
