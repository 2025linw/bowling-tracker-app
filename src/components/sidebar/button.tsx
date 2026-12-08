import { Route } from 'next';
import Link, { LinkProps } from 'next/link';
import {
  AnchorHTMLAttributes,
  ButtonHTMLAttributes,
  PropsWithChildren,
} from 'react';

type BaseProps = PropsWithChildren<{
  className?: string;
}>;

type ButtonAsButton = BaseProps &
  Omit<ButtonHTMLAttributes<HTMLButtonElement>, keyof BaseProps | 'href'> & {
    href?: never;
    onClick?: () => void;
  };

type ButtonAsLink<T extends string> = BaseProps &
  Omit<
    AnchorHTMLAttributes<HTMLAnchorElement>,
    keyof BaseProps | keyof LinkProps<T>
  > &
  Omit<LinkProps<T>, 'href' | 'children'> & {
    href: Route<T> | URL;
    onClick?: never;
  };

type ButtonProps<T extends string> = ButtonAsButton | ButtonAsLink<T>;

export default function Button<T extends string>({
  children,
  ...props
}: ButtonProps<T>) {
  const className = 'p-2 border rounded-md';

  if (!props.href) {
    return (
      <button className={className} onClick={props.onClick}>
        {children}
      </button>
    );
  }

  return (
    <Link className={className} href={props.href}>
      {children}
    </Link>
  );
}
