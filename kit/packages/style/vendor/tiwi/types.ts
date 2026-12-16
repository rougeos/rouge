import type {
  ComponentProps,
  ComponentRef,
  ElementType,
  JSX,
  NamedExoticComponent,
  PropsWithoutRef,
  RefAttributes,
} from "react";

//
// Tiwi component definition.
//

export interface TiwiProps {
  className?: string;
}

export type TiwiVariants<T extends string> = {
  [K in T]?: string;
};

export type TiwiVariantGroup<T extends string = string> = {
  [K in T]?: string;
};

export type TiwiDefaultVariants = {
  [K: string]: string | boolean | undefined;
};

export type TiwiVariantDefinition = {
  [K: string]: string | TiwiVariantGroup | TiwiDefaultVariants | undefined;
};

//
// Tiwi component props.
//

type TiwiVariantsMap<T extends string> = {
  [K in T]?: boolean;
};

export type TiwiVariantsProp<T extends string> =
  | TiwiVariantsMap<T>
  | ReadonlyArray<T | undefined>
  | T
  | false
  | null
  | undefined;

export type TiwiComponentProps<T extends string> = [T] extends [never]
  ? {}
  : {variants?: TiwiVariantsProp<T>};

type KeysOfUnion<T> = T extends T ? keyof T : never;

type ValueOfUnion<T, K extends PropertyKey> = T extends T
  ? K extends keyof T
    ? T[K]
    : never
  : never;

type TiwiVariantDefinitionKeys<T> = Exclude<
  Extract<KeysOfUnion<T>, string>,
  "$defaultVariants"
>;

type TiwiDirectVariantPropValue<T> = T extends string
  ? boolean | null
  : T extends object
    ? Extract<keyof T, string> | null
    : never;

export type TiwiBooleanVariantProps<T extends string> = {
  [K in T as `$${K}`]?: boolean | null;
};

export type TiwiDirectVariantProps<T> = {
  [K in TiwiVariantDefinitionKeys<T> as `$${K}`]?: TiwiDirectVariantPropValue<
    ValueOfUnion<T, K>
  >;
};

export type TiwiFlatVariantsOf<T> = {
  [K in TiwiVariantDefinitionKeys<T>]: Extract<
    ValueOfUnion<T, K>,
    string
  > extends never
    ? never
    : K;
}[TiwiVariantDefinitionKeys<T>];

type IsAny<T> = 0 extends 1 & T ? true : false;

type TiwiInvalidVariantDefinitionKeys<T> = {
  [K in TiwiVariantDefinitionKeys<T>]: T[K] extends
    | string
    | TiwiVariantGroup
    | undefined
    ? never
    : K;
}[TiwiVariantDefinitionKeys<T>];

type TiwiDefaultVariantsFor<T> = {
  [K in TiwiVariantDefinitionKeys<T>]?: Exclude<
    TiwiDirectVariantPropValue<T[K]>,
    null
  >;
};

type ValidateTiwiDefaultVariants<T> = "$defaultVariants" extends keyof T
  ? T["$defaultVariants"] extends undefined
    ? T
    : T["$defaultVariants"] extends object
      ? Exclude<
          Extract<keyof T["$defaultVariants"], string>,
          TiwiVariantDefinitionKeys<T>
        > extends never
        ? T["$defaultVariants"] extends TiwiDefaultVariantsFor<T>
          ? T
          : never
        : never
      : never
  : T;

type ValidateTiwiVariantDefinition<T> =
  IsAny<T> extends true
    ? T
    : string extends keyof T
      ? T
      : TiwiInvalidVariantDefinitionKeys<T> extends never
        ? ValidateTiwiDefaultVariants<T>
        : never;

type ValidateTiwiVariantDefinitions<
  T extends readonly TiwiVariantDefinition[],
> = {
  [K in keyof T]: ValidateTiwiVariantDefinition<T[K]>;
};

export type MergeTiwiVariantProps<A extends object, B extends object> = {
  [K in keyof A | keyof B]?: K extends keyof A
    ? K extends keyof B
      ? A[K] | B[K]
      : A[K]
    : K extends keyof B
      ? B[K]
      : never;
};

export type PropsWithoutVariants<P> = P extends any
  ? "variants" extends keyof P
    ? Omit<P, "variants">
    : P
  : P;

export type PropsWithoutTiwiVariantProps<
  P,
  TVariantProps extends object,
> = P extends any
  ? Omit<P, "variants" | Extract<keyof P, `$${string}`> | keyof TVariantProps>
  : P;

//
// Function.
//

export const tiwiComponentSymbol: unique symbol = Symbol("TiwiComponent");

export interface TiwiExoticComponent<
  TProps extends object,
  TRef,
  TVariant extends string,
  TVariantProps extends object = {},
> extends NamedExoticComponent<
  PropsWithoutRef<
    PropsWithoutTiwiVariantProps<TProps, TVariantProps> &
      TiwiComponentProps<TVariant> &
      TVariantProps
  > &
    RefAttributes<TRef>
> {
  [tiwiComponentSymbol]: true;
}

export type VariantsOf<T extends TiwiExoticComponent<any, any, any, any>> =
  T extends TiwiExoticComponent<any, any, infer TVariants, any>
    ? TVariants
    : never;

export type VariantPropsOf<T extends TiwiExoticComponent<any, any, any, any>> =
  T extends TiwiExoticComponent<any, any, any, infer TVariantProps>
    ? TVariantProps
    : never;

export interface TiwiBuilder<
  TProps extends object,
  TRef,
  TVariant extends string = never,
  TVariantProps extends object = {},
> {
  <T extends string = never>(
    classNames: TemplateStringsArray,
    ...variantDefinitions: TiwiVariants<T>[]
  ): TiwiExoticComponent<
    TProps,
    TRef,
    T | TVariant,
    MergeTiwiVariantProps<TVariantProps, TiwiBooleanVariantProps<T>>
  >;
  <const TDefinitions extends readonly TiwiVariantDefinition[]>(
    classNames: TemplateStringsArray,
    ...variantDefinitions: TDefinitions &
      ValidateTiwiVariantDefinitions<TDefinitions>
  ): TiwiExoticComponent<
    TProps,
    TRef,
    TVariant | TiwiFlatVariantsOf<TDefinitions[number]>,
    MergeTiwiVariantProps<
      TVariantProps,
      TiwiDirectVariantProps<TDefinitions[number]>
    >
  >;
}

// Ensure the Element accepts a `className` prop we can hand a string to.
//
// We check that a `string` is assignable *to* the component's `className`
// rather than that the component's `className` is assignable to `string`.
// The latter (the obvious `Props extends TiwiProps`) breaks for wrappers like
// React Native's `Animated.View`: Uniwind adds `className` via module
// augmentation, then `Animated` widens it to also accept animated values
// (e.g. `string | AnimatedNode`), which is no longer assignable to `string`.
// Checking the other direction still accepts those while rejecting components
// that have no `className` prop (or one that can't take a string).
export type ElementWithTiwiProps<E> =
  E extends TiwiExoticComponent<any, any, any, any>
    ? E
    : E extends ElementType<infer Props>
      ? Extract<keyof Props, `$${string}`> extends never
        ? "className" extends keyof Props
          ? string extends Props["className"]
            ? E
            : never
          : never
        : never
      : never;

export interface TiwiFunction {
  <E extends ElementType>(
    Element: ElementWithTiwiProps<E>
  ): TiwiBuilder<
    ComponentProps<E>,
    ComponentRef<E>,
    E extends TiwiExoticComponent<any, any, infer T, any> ? T : never,
    E extends TiwiExoticComponent<any, any, any, infer TProps> ? TProps : {}
  >;
}

export type IntrinsicElementsBuilderMap = {
  [K in keyof JSX.IntrinsicElements]: TiwiBuilder<
    JSX.IntrinsicElements[K],
    ComponentRef<K>
  >;
};

export interface Tiwi extends TiwiFunction, IntrinsicElementsBuilderMap {}
