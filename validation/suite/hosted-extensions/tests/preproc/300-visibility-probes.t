#if __has_cpp_attribute(gnu::visibility) && __has_cpp_attribute(__gnu__::__visibility__)
gnu_visibility
#endif
#if __has_attribute(visibility) && __has_attribute(__visibility__)
attribute_visibility
#endif
#if __has_cpp_attribute(visibility) || __has_cpp_attribute(other::visibility)
unexpected_visibility
#endif
