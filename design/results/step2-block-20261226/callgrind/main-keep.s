 1.0 push   %rbp
 1.0 push   %r15
 1.0 push   %r14
 1.0 push   %r13
 1.0 push   %r12
 1.0 push   %rbx
 1.0 sub    $0x98,%rsp
 1.0 mov    %rdi,%r14
 1.0 mov    0x60(%rdi),%r15
 1.0 lea    0x1(%r15),%eax
 1.0 and    $0x3,%eax
 1.0 mov    %rax,0x60(%rdi)
 1.0 movzbl 0x68(%rdi),%eax
 1.0 mov    (%rsi),%rcx
 1.0 test   %eax,%eax
 1.0 je     3cf47 <_RNvMs_NtCs4sufQ8ww1Sc_7session3viaNtB4_5Store4keep+0x87>
 1.0 cmp    $0x5,%ecx
 1.0 je     3d4d1 <_RNvMs_NtCs4sufQ8ww1Sc_7session3viaNtB4_5Store4keep+0x611>
 1.0 mov    0x8(%rsi),%r12
 1.0 mov    0x10(%rsi),%r13
 1.0 lea    -0x29b87(%rip),%rax        # 133d8 <anon.bb6c712cfeba36688fa561bc2284456a
 1.0 movslq (%rax,%rcx,4),%rcx
 1.0 add    %rax,%rcx
 1.0 mov    %r13,0x60(%rsp)
 1.0 jmp    *%rcx
 1.0 mov    $0x1,%bl
 1.0 mov    $0x1,%bpl
 1.0 mov    0x18(%rsi),%rcx
 1.0 cmp    $0x200,%r13
 1.0 setb   %al
 1.0 test   %rcx,%rcx
 1.0 sete   %dl
 1.0 or     %al,%dl
 1.0 cmp    $0x1,%dl
 1.0 je     3d32c <_RNvMs_NtCs4sufQ8ww1Sc_7session3viaNtB4_5Store4keep+0x46c>
 1.0 mov    %rcx,0x10(%rsp)
 1.0 mov    %rbp,0x18(%rsp)
 1.0 movaps 0x70(%rsp),%xmm0
 1.0 movaps 0x80(%rsp),%xmm1
 1.0 movups %xmm0,0x20(%rsp)
 1.0 movups %xmm1,0x30(%rsp)
 1.0 mov    %r13,0x40(%rsp)
 1.0 mov    %rax,0x48(%rsp)
 1.0 movw   $0x0,0x50(%rsp)
 1.0 mov    %bl,0x54(%rsp)
 1.0 mov    0xc(%rsp),%eax
 1.0 mov    %al,0x55(%rsp)
 1.0 cmp    %r12,%r15
 1.0 jae    3d50b <_RNvMs_NtCs4sufQ8ww1Sc_7session3viaNtB4_5Store4keep+0x64b>
 1.0 lea    (%r15,%r15,8),%r15
 1.0 shl    $0x3,%r15
 1.0 add    0x8(%r14),%r15
 1.0 mov    %r15,%rdi
 1.0 call   3c750 <_RINvNtCs5GeXAl2Q6LU_4core3ptr9drop_glueNtNtCs9OJr2O41yJH_11base_b
 1.0 mov    0x60(%rsp),%rbp
 1.0 mov    0x50(%rsp),%rax
 1.0 mov    %rax,0x40(%r15)
 1.0 movups 0x10(%rsp),%xmm0
 1.0 movups 0x20(%rsp),%xmm1
 1.0 movups 0x30(%rsp),%xmm2
 1.0 movups 0x40(%rsp),%xmm3
 1.0 movups %xmm3,0x30(%r15)
 1.0 movups %xmm2,0x20(%r15)
 1.0 movups %xmm1,0x10(%r15)
 1.0 movups %xmm0,(%r15)
 1.0 jmp    3d44e <_RNvMs_NtCs4sufQ8ww1Sc_7session3viaNtB4_5Store4keep+0x58e>
 1.0 mov    %ebx,0x8(%rsp)
 1.0 mov    %r13,%rbx
 1.0 shr    $0x3,%rbx
 1.0 mov    %r13d,%eax
 1.0 and    $0x7,%eax
 1.0 cmp    $0x1,%rax
 1.0 sbb    $0xffffffffffffffff,%rbx
 1.0 mov    %rbx,%rax
 1.0 shr    $0x20,%rax
 1.0 jne    3d463 <_RNvMs_NtCs4sufQ8ww1Sc_7session3viaNtB4_5Store4keep+0x5a3>
 1.0 mov    %ebp,0xc(%rsp)
 1.0 lea    0x8(,%rbx,8),%rbp
 1.0 call   *0x6ed4c(%rip)        # ac0b0 <_DYNAMIC+0x2e0>
 1.0 lock incq 0x71624(%rip)        # ae990 <_RNvCs4sufQ8ww1Sc_7session11ALLOCATIONS.
 1.0 mov    %rbp,%rdi
 1.0 call   *0x6ee4b(%rip)        # ac1c0 <malloc@GLIBC_2.2.5>
 1.0 test   %rax,%rax
 1.0 je     3d4ea <_RNvMs_NtCs4sufQ8ww1Sc_7session3viaNtB4_5Store4keep+0x62a>
 1.0 mov    %rax,%r13
 1.0 lea    (%rax,%rbx,8),%rbp
 1.0 movl   $0x1,(%rax,%rbx,8)
 1.0 mov    %ebx,0x4(%rax,%rbx,8)
 1.0 mov    %rax,%rdi
 1.0 mov    %r12,%rsi
 1.0 mov    0x60(%rsp),%rbx
 1.0 mov    %rbx,%rdx
 1.0 call   *0x6ed1c(%rip)        # ac0c0 <memcpy@GLIBC_2.14>
 1.0 mov    $0x1,%ecx
 1.0 mov    %rbx,%rax
 1.0 mov    0x8(%rsp),%ebx
 1.0 mov    0x10(%r14),%r12
 1.0 cmp    $0x4,%r12
 1.0 jae    3d297 <_RNvMs_NtCs4sufQ8ww1Sc_7session3viaNtB4_5Store4keep+0x3d7>
 1.0 mov    %rbp,%rax
 1.0 add    $0x98,%rsp
 1.0 pop    %rbx
 1.0 pop    %r12
 1.0 pop    %r13
 1.0 pop    %r14
 1.0 pop    %r15
 1.0 pop    %rbp
 1.0 ret
