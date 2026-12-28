import { fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { TOOLS_DEMO } from '../data/content';
import { RELEASE_METADATA } from '../data/release';
import { REPO_URL } from '../data/repository';
import { Hero } from './Hero';

beforeEach(() => {
  vi.stubGlobal('matchMedia', () => ({
    matches: true,
    addEventListener: vi.fn(),
    removeEventListener: vi.fn(),
  }));
});
afterEach(() => vi.unstubAllGlobals());

it('keeps poster controls independent from the folder toggle', () => {
  const select = vi.fn();
  render(<Hero onVerify={vi.fn()} onSelectTool={select} />);
  const folder = screen.getByRole('button', { name: /Close 3D/ });
  TOOLS_DEMO.forEach(({ name }, index) => {
    fireEvent.click(screen.getByRole('button', { name }));
    expect(select).toHaveBeenLastCalledWith(index);
    expect(folder).toHaveAttribute('aria-expanded', 'true');
  });
  fireEvent.click(folder);
  expect(screen.queryByRole('button', { name: 'Video Studio' })).toBeNull();
  fireEvent.click(folder);
  expect(screen.getByRole('button', { name: 'Video Studio' })).toBeVisible();
});

it('uses official release metadata, repository and verification callback', () => {
  const verify = vi.fn();
  render(<Hero onVerify={verify} onSelectTool={vi.fn()} />);
  expect(
    screen.getByRole('link', { name: /Download for Windows/ })
  ).toHaveAttribute('href', RELEASE_METADATA.downloadUrl);
  expect(
    screen.getByRole('link', { name: /Free & open source/ })
  ).toHaveAttribute('href', REPO_URL);
  fireEvent.click(screen.getByRole('button', { name: 'Verify download' }));
  expect(verify).toHaveBeenCalledOnce();
});
